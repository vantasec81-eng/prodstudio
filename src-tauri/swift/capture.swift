// Assistant de capture piloté par Rust.
//   capture-helper list
//   capture-helper preview <options>
//   capture-helper record <dossier> <options>
// Options : --display ID | --window ID, --camera UID|none, --mic UID|none, --height 720|1080, --exclude-pid PID
// Commandes sur l'entrée standard : pause, resume, stop. La fermeture de l'entrée vaut « stop ».
// Événements : une ligne JSON chacun sur la sortie standard.
import AppKit
import AVFoundation
import ImageIO
import ScreenCaptureKit
import VideoToolbox

let outputLock = NSLock()
func emit(_ event: [String: Any]) {
    guard let data = try? JSONSerialization.data(withJSONObject: event, options: [.sortedKeys]) else { return }
    outputLock.lock(); defer { outputLock.unlock() }
    FileHandle.standardOutput.write(data + Data([10]))
}

struct Failure: Error { let message: String }

/// ScreenCaptureKit peut ne jamais répondre : on préfère une erreur claire à un processus bloqué,
/// qui bloquerait aussi les suivants. À n'utiliser qu'avant l'ouverture d'un fichier.
func withDeadline<T>(_ seconds: Double = 8, _ operation: () async throws -> T) async rethrows -> T {
    let alarm = DispatchWorkItem {
        emit(["type": "error", "message": "La capture d'écran de macOS ne répond pas. Réessayez."])
        exit(1)
    }
    DispatchQueue.global().asyncAfter(deadline: .now() + seconds, execute: alarm)
    defer { alarm.cancel() }
    return try await operation()
}

let hostClock = CMClockGetHostTimeClock()
func hostNow() -> CMTime { CMClockGetTime(hostClock) }

func retimed(_ buffer: CMSampleBuffer, to time: CMTime) -> CMSampleBuffer? {
    var timing = CMSampleTimingInfo(duration: .invalid, presentationTimeStamp: time, decodeTimeStamp: .invalid)
    var copy: CMSampleBuffer?
    CMSampleBufferCreateCopyWithNewTiming(allocator: nil, sampleBuffer: buffer, sampleTimingEntryCount: 1,
                                          sampleTimingArray: &timing, sampleBufferOut: &copy)
    return copy
}

/// Un fichier .mov écrit par fragments : il reste lisible si le processus est interrompu.
final class Writer {
    let writer: AVAssetWriter
    let video: AVAssetWriterInput
    var audio: AVAssetWriterInput?
    var start: CMTime?
    var last: CMSampleBuffer?

    init(url: URL, width: Int, height: Int, withAudio: Bool) throws {
        // AVAssetWriter refuse d'écraser un fichier existant : les sources sont protégées.
        writer = try AVAssetWriter(outputURL: url, fileType: .mov)
        writer.movieFragmentInterval = CMTime(seconds: 2, preferredTimescale: 600)
        video = AVAssetWriterInput(mediaType: .video, outputSettings: [
            AVVideoCodecKey: AVVideoCodecType.h264, AVVideoWidthKey: width, AVVideoHeightKey: height,
        ])
        video.expectsMediaDataInRealTime = true
        writer.add(video)
        if withAudio {
            let input = AVAssetWriterInput(mediaType: .audio, outputSettings: [
                AVFormatIDKey: kAudioFormatMPEG4AAC, AVSampleRateKey: 48000,
                AVNumberOfChannelsKey: 1, AVEncoderBitRateKey: 128_000,
            ])
            input.expectsMediaDataInRealTime = true
            writer.add(input)
            audio = input
        }
        guard writer.startWriting() else { throw Failure(message: "écriture impossible : \(String(describing: writer.error))") }
    }

    func begin(at time: CMTime) {
        start = time
        writer.startSession(atSourceTime: time)
    }

    func appendVideo(_ buffer: CMSampleBuffer) {
        if start == nil { begin(at: buffer.presentationTimeStamp) }
        if buffer.presentationTimeStamp >= start!, video.isReadyForMoreMediaData, video.append(buffer) { last = buffer }
    }

    func appendAudio(_ buffer: CMSampleBuffer) {
        guard let start, buffer.presentationTimeStamp >= start, let audio, audio.isReadyForMoreMediaData else { return }
        audio.append(buffer)
    }

    func finish(at end: CMTime) async throws {
        guard start != nil else { writer.cancelWriting(); return }
        // Écran immobile : la dernière image est répétée jusqu'à la fin.
        if let last, end > last.presentationTimeStamp, let copy = retimed(last, to: end), video.isReadyForMoreMediaData {
            video.append(copy)
        }
        video.markAsFinished()
        audio?.markAsFinished()
        writer.endSession(atSourceTime: end)
        await writer.finishWriting()
        if writer.status != .completed { throw Failure(message: "écriture : \(String(describing: writer.error))") }
    }
}

struct Options {
    var display: CGDirectDisplayID?
    var window: CGWindowID?
    var camera = "none"
    var mic = "none"
    var height = 1080
    var excludePid: pid_t?

    init(_ args: [String]) {
        var index = 0
        while index + 1 < args.count {
            let value = args[index + 1]
            switch args[index] {
            case "--display": display = CGDirectDisplayID(value)
            case "--window": window = CGWindowID(value)
            case "--camera": camera = value
            case "--mic": mic = value
            case "--height": height = value == "720" ? 720 : 1080
            case "--exclude-pid": excludePid = pid_t(value)
            default: break
            }
            index += 2
        }
    }
}

struct Segment {
    let number: Int
    let start: CMTime
    let screen: Writer
    let camera: Writer?
}

/// Tout l'état mutable est confiné à `queue`.
final class Recorder: NSObject, SCStreamOutput, SCStreamDelegate,
    AVCaptureVideoDataOutputSampleBufferDelegate, AVCaptureAudioDataOutputSampleBufferDelegate, @unchecked Sendable {
    let queue = DispatchQueue(label: "capture")
    let options: Options
    let folder: URL?
    let session = AVCaptureSession()
    var stream: SCStream?
    var audioOutput: AVCaptureAudioDataOutput?
    var size = (width: 1280, height: 720)
    var cameraSize = (width: 1280, height: 720)
    var segment: Segment?
    var count = 0
    var recorded = 0.0
    var latestScreen: CMSampleBuffer?
    var lastCamera: Date?
    var lastAudio: Date?
    var lastCameraPreview = Date.distantPast
    var lastScreenPreview = Date.distantPast
    let thumbnails = Thumbnailer()
    var onFatal: ((String) -> Void)?

    init(options: Options, folder: URL?) {
        self.options = options
        self.folder = folder
    }

    var hasCamera: Bool { options.camera != "none" }
    var hasMic: Bool { options.mic != "none" }
    var sessionClock: CMClock { session.synchronizationClock ?? hostClock }

    func start() async throws {
        if !CGPreflightScreenCaptureAccess() && !CGRequestScreenCaptureAccess() {
            throw Failure(message: "Autorisation « Enregistrement de l'écran » refusée (Réglages Système > Confidentialité et sécurité).")
        }
        try await startDevices()
        try await startScreen()
    }

    private func startDevices() async throws {
        if hasCamera {
            guard await AVCaptureDevice.requestAccess(for: .video) else { throw Failure(message: "Autorisation Caméra refusée.") }
            guard let device = AVCaptureDevice(uniqueID: options.camera) else { throw Failure(message: "Caméra introuvable.") }
            session.sessionPreset = .hd1280x720
            session.addInput(try AVCaptureDeviceInput(device: device))
            let output = AVCaptureVideoDataOutput()
            output.setSampleBufferDelegate(self, queue: queue)
            session.addOutput(output)
        }
        if hasMic {
            guard await AVCaptureDevice.requestAccess(for: .audio) else { throw Failure(message: "Autorisation Microphone refusée.") }
            guard let device = AVCaptureDevice(uniqueID: options.mic) else { throw Failure(message: "Microphone introuvable.") }
            session.addInput(try AVCaptureDeviceInput(device: device))
            let output = AVCaptureAudioDataOutput()
            output.setSampleBufferDelegate(self, queue: queue)
            session.addOutput(output)
            audioOutput = output
        }
        if hasCamera || hasMic { session.startRunning() }
    }

    private func startScreen() async throws {
        let content = try await withDeadline { try await SCShareableContent.excludingDesktopWindows(false, onScreenWindowsOnly: true) }
        let filter: SCContentFilter
        if let id = options.window {
            guard let window = content.windows.first(where: { $0.windowID == id }) else { throw Failure(message: "Fenêtre introuvable.") }
            filter = SCContentFilter(desktopIndependentWindow: window)
        } else {
            guard let display = content.displays.first(where: { $0.displayID == options.display })
            else { throw Failure(message: "L'écran choisi n'est plus disponible.") }
            let excluded = content.applications.filter { $0.processID == options.excludePid }
            filter = SCContentFilter(display: display, excludingApplications: excluded, exceptingWindows: [])
        }
        let pixels = (width: filter.contentRect.width * CGFloat(filter.pointPixelScale),
                      height: filter.contentRect.height * CGFloat(filter.pointPixelScale))
        let scale = min(1, CGFloat(options.height) * 16 / 9 / pixels.width, CGFloat(options.height) / pixels.height)
        size = (Int(pixels.width * scale) / 2 * 2, Int(pixels.height * scale) / 2 * 2)
        let config = SCStreamConfiguration()
        config.width = size.width
        config.height = size.height
        config.minimumFrameInterval = CMTime(value: 1, timescale: 30)
        config.showsCursor = true
        let stream = SCStream(filter: filter, configuration: config, delegate: self)
        try stream.addStreamOutput(self, type: .screen, sampleHandlerQueue: queue)
        try await withDeadline { try await stream.startCapture() }
        self.stream = stream
    }

    var ready: Bool { queue.sync { latestScreen != nil && (!hasCamera || lastCamera != nil) && (!hasMic || lastAudio != nil) } }

    func openSegment() throws {
        try queue.sync {
            guard let folder, segment == nil, let latestScreen else { return }
            count += 1
            let name = String(format: "%03d", count)
            let start = hostNow()
            let screen = try Writer(url: folder.appendingPathComponent("screen-\(name).mov"),
                                    width: size.width, height: size.height, withAudio: false)
            screen.begin(at: start)
            if let first = retimed(latestScreen, to: start) { screen.appendVideo(first) }
            var camera: Writer?
            if hasCamera {
                camera = try Writer(url: folder.appendingPathComponent("camera-\(name).mov"),
                                    width: cameraSize.width, height: cameraSize.height, withAudio: hasMic)
            } else if hasMic {
                throw Failure(message: "Le micro seul, sans caméra, n'est pas pris en charge.")
            }
            segment = Segment(number: count, start: start, screen: screen, camera: camera)
        }
    }

    /// Clôt le segment en cours et écrit son fichier de synchronisation.
    func closeSegment() async throws {
        let end = hostNow()
        let closing: Segment? = queue.sync {
            defer { segment = nil }
            return segment
        }
        guard let closing, let folder else { return }
        let duration = CMTimeGetSeconds(end - closing.start)
        recorded += duration
        try await closing.screen.finish(at: end)
        if let camera = closing.camera { try await camera.finish(at: CMSyncConvertTime(end, from: hostClock, to: sessionClock)) }
        writeTiming(closing, duration: duration)
        emit(["type": "segment", "number": closing.number, "duration": duration, "folder": folder.path])
    }

    private func writeTiming(_ segment: Segment, duration: Double?) {
        guard let folder else { return }
        var timing: [String: Any] = ["number": segment.number]
        if let start = segment.camera?.start {
            let onHost = CMSyncConvertTime(start, from: sessionClock, to: hostClock)
            timing["camera_offset_s"] = CMTimeGetSeconds(onHost - segment.start)
        }
        if let duration { timing["duration_s"] = duration }
        let url = folder.appendingPathComponent(String(format: "segment-%03d.json", segment.number))
        if let data = try? JSONSerialization.data(withJSONObject: timing, options: [.sortedKeys]) {
            try? data.write(to: url, options: .atomic)
        }
    }

    func stop() async throws {
        try await closeSegment()
        try? await stream?.stopCapture()
        if session.isRunning { session.stopRunning() }
    }

    func tick() {
        var event: [String: Any] = ["type": "tick"]
        var elapsed = recorded
        if let segment { elapsed += CMTimeGetSeconds(hostNow() - segment.start) }
        event["elapsed"] = elapsed
        if let power = audioOutput?.connections.first?.audioChannels.first?.averagePowerLevel, power.isFinite {
            event["level"] = power
        }
        emit(event)
        // Un périphérique débranché cesse d'envoyer des données.
        if let lastCamera, Date().timeIntervalSince(lastCamera) > 3 { onFatal?("La caméra ne répond plus.") }
        if let lastAudio, Date().timeIntervalSince(lastAudio) > 3 { onFatal?("Le microphone ne répond plus.") }
    }

    func stream(_ stream: SCStream, didOutputSampleBuffer buffer: CMSampleBuffer, of type: SCStreamOutputType) {
        guard type == .screen, buffer.isValid,
              let info = CMSampleBufferGetSampleAttachmentsArray(buffer, createIfNecessary: false) as? [[SCStreamFrameInfo: Any]],
              let raw = info.first?[.status] as? Int, SCFrameStatus(rawValue: raw) == .complete else { return }
        latestScreen = buffer
        segment?.screen.appendVideo(buffer)
        if Date().timeIntervalSince(lastScreenPreview) > 0.5 {
            lastScreenPreview = Date()
            thumbnails.send(buffer, source: "screen", width: 640)
        }
    }

    func stream(_ stream: SCStream, didStopWithError error: Error) {
        queue.async { self.onFatal?("La capture de l'écran s'est arrêtée : \(error.localizedDescription)") }
    }

    func captureOutput(_ output: AVCaptureOutput, didOutput buffer: CMSampleBuffer, from connection: AVCaptureConnection) {
        // La webcam peut livrer une première image horodatée à 0 : elle fausserait la synchronisation.
        let time = buffer.presentationTimeStamp
        guard time.seconds > 0 else { return }
        // Les images antérieures au début du segment sont ignorées.
        let afterStart = segment.map { time >= CMSyncConvertTime($0.start, from: hostClock, to: sessionClock) } ?? false
        if output is AVCaptureVideoDataOutput {
            lastCamera = Date()
            if let pixels = buffer.imageBuffer { cameraSize = (CVPixelBufferGetWidth(pixels), CVPixelBufferGetHeight(pixels)) }
            if afterStart, let segment, let camera = segment.camera {
                let first = camera.start == nil
                camera.appendVideo(buffer)
                // Écrit dès le début : indispensable pour récupérer un segment interrompu.
                if first { writeTiming(segment, duration: nil) }
            }
            if Date().timeIntervalSince(lastCameraPreview) > 0.125 {
                lastCameraPreview = Date()
                thumbnails.send(buffer, source: "camera", width: 320)
            }
        } else {
            lastAudio = Date()
            if afterStart { segment?.camera?.appendAudio(buffer) }
        }
    }
}

/// Vignettes d'aperçu, sur leur propre file : un aperçu lent ne doit jamais retarder l'enregistrement.
final class Thumbnailer: @unchecked Sendable {
    private let queue = DispatchQueue(label: "preview", qos: .utility)
    private let lock = NSLock()
    private var busy: Set<String> = []

    func send(_ buffer: CMSampleBuffer, source: String, width: Int) {
        guard let pixels = buffer.imageBuffer else { return }
        // Image précédente pas encore traitée : on saute celle-ci.
        guard lock.withLock({ busy.insert(source).inserted }) else { return }
        queue.async {
            defer { _ = self.lock.withLock { self.busy.remove(source) } }
            var full: CGImage?
            VTCreateCGImageFromCVPixelBuffer(pixels, options: nil, imageOut: &full)
            guard let full else { return }
            let height = max(1, full.height * width / full.width)
            guard let context = CGContext(data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0,
                                          space: CGColorSpaceCreateDeviceRGB(),
                                          bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue) else { return }
            context.draw(full, in: CGRect(x: 0, y: 0, width: width, height: height))
            let data = NSMutableData()
            guard let small = context.makeImage(),
                  let output = CGImageDestinationCreateWithData(data, "public.jpeg" as CFString, 1, nil) else { return }
            CGImageDestinationAddImage(output, small, [kCGImageDestinationLossyCompressionQuality: 0.6] as CFDictionary)
            guard CGImageDestinationFinalize(output) else { return }
            emit(["type": "frame", "source": source, "jpeg": (data as Data).base64EncodedString()])
        }
    }
}

func list(excludePid: pid_t?) async throws {
    let cameras = AVCaptureDevice.DiscoverySession(deviceTypes: [.builtInWideAngleCamera, .external, .continuityCamera],
                                                   mediaType: .video, position: .unspecified).devices
    let mics = AVCaptureDevice.DiscoverySession(deviceTypes: [.microphone], mediaType: .audio, position: .unspecified).devices
    let describe = { (d: AVCaptureDevice) in ["id": d.uniqueID, "name": d.localizedName] }
    let content = try await withDeadline { try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: true) }
    let windows: [[String: Any]] = content.windows.compactMap { window in
        guard window.windowLayer == 0, window.frame.width > 200, window.frame.height > 150,
              let app = window.owningApplication, app.processID != excludePid,
              let title = window.title, !title.isEmpty else { return nil }
        return ["id": window.windowID, "name": "\(app.applicationName) — \(title)"]
    }
    emit([
        "type": "devices",
        "displays": content.displays.enumerated().map { ["id": $1.displayID, "name": "Écran \($0 + 1) (\($1.width)×\($1.height))"] },
        "windows": windows,
        "cameras": cameras.map(describe),
        "microphones": mics.map(describe),
    ])
}

/// Lignes reçues de Rust ; la fin de l'entrée vaut « stop ».
func commands() -> AsyncStream<String> {
    AsyncStream { continuation in
        Thread.detachNewThread {
            while let line = readLine() { continuation.yield(line) }
            continuation.yield("stop")
            continuation.finish()
        }
    }
}

@main struct Main {
    static func main() async {
        var args = Array(CommandLine.arguments.dropFirst())
        guard !args.isEmpty else { exit(2) }
        let mode = args.removeFirst()
        // Ouvre la connexion au serveur graphique avant tout appel à ScreenCaptureKit.
        _ = await MainActor.run { NSApplication.shared.setActivationPolicy(.prohibited) }
        do {
            if mode == "list" {
                try await list(excludePid: Options(args).excludePid)
                return
            }
            let folder = mode == "record" && !args.isEmpty ? URL(fileURLWithPath: args.removeFirst(), isDirectory: true) : nil
            // Sans cela, l'écran se met en veille pendant un long cours et la capture s'arrête.
            // L'activité prend fin avec le processus.
            let awake = folder.map { _ in
                ProcessInfo.processInfo.beginActivity(
                    options: [.userInitiated, .idleDisplaySleepDisabled], reason: "Enregistrement d'un cours")
            }
            defer { if let awake { ProcessInfo.processInfo.endActivity(awake) } }
            let recorder = Recorder(options: Options(args), folder: folder)
            let (stream, input) = AsyncStream<String>.makeStream()
            recorder.onFatal = { message in input.yield("fatal:" + message) }
            Task { for await line in commands() { input.yield(line) } }
            try await recorder.start()

            let deadline = Date().addingTimeInterval(10)
            while !recorder.ready {
                if Date() > deadline { throw Failure(message: "Un périphérique n'envoie aucune donnée.") }
                try await Task.sleep(for: .milliseconds(50))
            }
            if folder != nil {
                try recorder.openSegment()
                emit(["type": "state", "state": "recording"])
            } else {
                emit(["type": "state", "state": "preview"])
            }
            let timer = DispatchSource.makeTimerSource(queue: recorder.queue)
            timer.schedule(deadline: .now(), repeating: .milliseconds(100))
            timer.setEventHandler { recorder.tick() }
            timer.resume()

            var failure: String?
            for await line in stream {
                if line == "pause", folder != nil {
                    try await recorder.closeSegment()
                    emit(["type": "state", "state": "paused"])
                } else if line == "resume", folder != nil {
                    try recorder.openSegment()
                    emit(["type": "state", "state": "recording"])
                } else if line == "stop" {
                    break
                } else if line.hasPrefix("fatal:") {
                    failure = String(line.dropFirst(6))
                    break
                }
            }
            timer.cancel()
            // Les sources sont clôturées même après une panne.
            try await recorder.stop()
            if let failure { throw Failure(message: failure) }
            emit(["type": "done", "duration": recorder.recorded])
        } catch {
            emit(["type": "error", "message": (error as? Failure)?.message ?? error.localizedDescription])
            exit(1)
        }
    }
}
