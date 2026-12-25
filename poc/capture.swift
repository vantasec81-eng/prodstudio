// Prototype Phase 0 : écran (ScreenCaptureKit) + webcam et micro (AVFoundation).
// Usage : capture <dossier> [secondes]
// Produit screen.mp4, camera.mp4 et timing.json (décalage entre les deux sur l'horloge hôte).
import AVFoundation
import ScreenCaptureKit

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data(("ERREUR: " + message + "\n").utf8))
    exit(1)
}

/// Un fichier MP4 : la piste vidéo ouvre la session, l'audio antérieur est ignoré.
final class Writer {
    let writer: AVAssetWriter
    let video: AVAssetWriterInput
    var audio: AVAssetWriterInput?
    var start: CMTime?
    var last: CMSampleBuffer?
    var videoFrames = 0
    var audioBuffers = 0

    init(url: URL, width: Int, height: Int, withAudio: Bool) throws {
        writer = try AVAssetWriter(outputURL: url, fileType: .mp4)
        video = AVAssetWriterInput(mediaType: .video, outputSettings: [
            AVVideoCodecKey: AVVideoCodecType.h264,
            AVVideoWidthKey: width, AVVideoHeightKey: height,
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
        guard writer.startWriting() else { throw writer.error! }
    }

    func appendVideo(_ buffer: CMSampleBuffer) {
        if start == nil {
            start = buffer.presentationTimeStamp
            writer.startSession(atSourceTime: start!)
        }
        if video.isReadyForMoreMediaData, video.append(buffer) {
            videoFrames += 1
            last = buffer
        }
    }

    func appendAudio(_ buffer: CMSampleBuffer) {
        guard let start, buffer.presentationTimeStamp >= start, let audio else { return }
        if audio.isReadyForMoreMediaData, audio.append(buffer) { audioBuffers += 1 }
    }

    /// ScreenCaptureKit n'envoie rien si l'écran est immobile : on répète la dernière image à la fin.
    func finish(at end: CMTime) async {
        if let last, end > last.presentationTimeStamp {
            var timing = CMSampleTimingInfo(duration: .invalid, presentationTimeStamp: end, decodeTimeStamp: .invalid)
            var copy: CMSampleBuffer?
            CMSampleBufferCreateCopyWithNewTiming(allocator: nil, sampleBuffer: last, sampleTimingEntryCount: 1,
                                                  sampleTimingArray: &timing, sampleBufferOut: &copy)
            if let copy, video.isReadyForMoreMediaData { video.append(copy) }
        }
        video.markAsFinished()
        audio?.markAsFinished()
        // Sans cette borne, l'image finale hérite de la durée de l'intervalle précédent.
        if start != nil { writer.endSession(atSourceTime: end) }
        await writer.finishWriting()
        if writer.status != .completed { fail("écriture : \(String(describing: writer.error))") }
    }
}

final class Recorder: NSObject, SCStreamOutput, AVCaptureVideoDataOutputSampleBufferDelegate,
                      AVCaptureAudioDataOutputSampleBufferDelegate {
    let queue = DispatchQueue(label: "capture")
    var screen: Writer!
    var camera: Writer!

    func stream(_ stream: SCStream, didOutputSampleBuffer buffer: CMSampleBuffer, of type: SCStreamOutputType) {
        guard type == .screen, buffer.isValid,
              let info = CMSampleBufferGetSampleAttachmentsArray(buffer, createIfNecessary: false) as? [[SCStreamFrameInfo: Any]],
              let raw = info.first?[.status] as? Int, SCFrameStatus(rawValue: raw) == .complete else { return }
        screen.appendVideo(buffer)
    }

    func captureOutput(_ output: AVCaptureOutput, didOutput buffer: CMSampleBuffer, from connection: AVCaptureConnection) {
        // La webcam peut livrer une première image horodatée à 0 : elle fausserait la synchronisation.
        guard buffer.presentationTimeStamp.seconds > 0 else { return }
        if output is AVCaptureVideoDataOutput { camera.appendVideo(buffer) } else { camera.appendAudio(buffer) }
    }
}

@main struct Main {
    static func main() async throws {
        let args = CommandLine.arguments
        guard args.count >= 2 else { fail("usage : capture <dossier> [secondes]") }
        let folder = URL(fileURLWithPath: args[1], isDirectory: true)
        let seconds = args.count > 2 ? Double(args[2]) ?? 8 : 8
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        for name in ["screen.mp4", "camera.mp4"] where FileManager.default.fileExists(atPath: folder.appendingPathComponent(name).path) {
            fail("\(name) existe déjà : un original n'est jamais écrasé")
        }

        // Autorisations
        if !CGPreflightScreenCaptureAccess() && !CGRequestScreenCaptureAccess() {
            fail("autorisation Enregistrement de l'écran refusée (Réglages > Confidentialité et sécurité)")
        }
        for type in [AVMediaType.video, .audio] where await !AVCaptureDevice.requestAccess(for: type) {
            fail("autorisation \(type == .video ? "Caméra" : "Microphone") refusée")
        }

        guard let cam = AVCaptureDevice.default(for: .video) else { fail("aucune caméra") }
        guard let mic = AVCaptureDevice.default(for: .audio) else { fail("aucun microphone") }
        let content = try await SCShareableContent.excludingDesktopWindows(false, onScreenWindowsOnly: true)
        guard let display = content.displays.first else { fail("aucun écran") }
        print("Écran \(display.width)x\(display.height), \(content.windows.count) fenêtres")
        print("Caméra : \(cam.localizedName)\nMicro : \(mic.localizedName)")

        let recorder = Recorder()

        // Webcam + micro
        let session = AVCaptureSession()
        session.sessionPreset = .hd1280x720
        session.addInput(try AVCaptureDeviceInput(device: cam))
        session.addInput(try AVCaptureDeviceInput(device: mic))
        let videoOut = AVCaptureVideoDataOutput()
        let audioOut = AVCaptureAudioDataOutput()
        videoOut.setSampleBufferDelegate(recorder, queue: recorder.queue)
        audioOut.setSampleBufferDelegate(recorder, queue: recorder.queue)
        session.addOutput(videoOut)
        session.addOutput(audioOut)
        recorder.camera = try Writer(url: folder.appendingPathComponent("camera.mp4"), width: 1280, height: 720, withAudio: true)

        // Écran en 1080p maximum, 30 i/s
        let scale = min(1, 1920.0 / Double(display.width), 1080.0 / Double(display.height))
        let config = SCStreamConfiguration()
        config.width = Int(Double(display.width) * scale) / 2 * 2
        config.height = Int(Double(display.height) * scale) / 2 * 2
        config.minimumFrameInterval = CMTime(value: 1, timescale: 30)
        config.showsCursor = true
        recorder.screen = try Writer(url: folder.appendingPathComponent("screen.mp4"), width: config.width, height: config.height, withAudio: false)
        let stream = SCStream(filter: SCContentFilter(display: display, excludingWindows: []), configuration: config, delegate: nil)
        try stream.addStreamOutput(recorder, type: .screen, sampleHandlerQueue: recorder.queue)

        session.startRunning()
        try await stream.startCapture()
        print("Enregistrement de \(seconds) s…")
        try await Task.sleep(for: .seconds(seconds))
        let end = CMClockGetTime(CMClockGetHostTimeClock())
        let clock = session.synchronizationClock ?? CMClockGetHostTimeClock()
        try await stream.stopCapture()
        session.stopRunning()
        recorder.queue.sync {}

        guard let screenStart = recorder.screen.start, let camStart = recorder.camera.start else { fail("aucune image reçue") }
        await recorder.screen.finish(at: end)
        await recorder.camera.finish(at: CMSyncConvertTime(end, from: CMClockGetHostTimeClock(), to: clock))

        let camOnHost = CMSyncConvertTime(camStart, from: clock, to: CMClockGetHostTimeClock())
        let timing: [String: Any] = [
            "camera_offset_s": CMTimeGetSeconds(camOnHost - screenStart),
            "screen_frames": recorder.screen.videoFrames,
            "camera_frames": recorder.camera.videoFrames,
            "audio_buffers": recorder.camera.audioBuffers,
        ]
        let json = try JSONSerialization.data(withJSONObject: timing, options: [.prettyPrinted, .sortedKeys])
        try json.write(to: folder.appendingPathComponent("timing.json"))
        print(String(decoding: json, as: UTF8.self))
    }
}
