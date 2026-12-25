import { useEffect, useState, type ReactNode } from "react";
import { Circle, Eye, Pause, Play, RefreshCw, Square } from "lucide-react";
import { ErrorState, LoadingState } from "@/components/feedback/states";
import { Page } from "@/components/layout/page";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { formatDuration } from "@/services/format";
import { listDevices } from "@/services/ipc";
import { useAsync } from "@/services/use-async";
import type { CaptureConfig, Corner, Devices } from "@/types/app";
import { MicLevel, Preview } from "./preview";
import type { CaptureControls } from "./use-capture";

interface Settings {
  source: string;
  camera: string;
  mic: string;
  height: 720 | 1080;
  corner: Corner;
  webcamSize: number;
}

const STORAGE = "capture-settings";
const DEFAULTS: Settings = {
  source: "",
  camera: "",
  mic: "",
  height: 1080,
  corner: "bottom-right",
  webcamSize: 0.22,
};

function savedSettings(): Settings {
  try {
    return { ...DEFAULTS, ...JSON.parse(localStorage.getItem(STORAGE) ?? "{}") };
  } catch {
    return DEFAULTS;
  }
}

/** Remplace un choix mémorisé devenu indisponible par le premier périphérique présent. */
function toConfig(settings: Settings, devices: Devices): CaptureConfig | undefined {
  const sources = [
    ...devices.displays.map((d) => `display:${d.id}`),
    ...devices.windows.map((w) => `window:${w.id}`),
  ];
  // Une fenêtre disparue n'est jamais remplacée par l'écran entier : il faut choisir à nouveau.
  const lostWindow = settings.source.startsWith("window:") && !sources.includes(settings.source);
  const source = lostWindow
    ? undefined
    : sources.includes(settings.source)
      ? settings.source
      : sources[0];
  if (!source) return undefined;
  const [sourceKind, id] = source.split(":");
  const pick = (list: { id: string }[], wanted: string) =>
    wanted === "none" ? null : ((list.find((d) => d.id === wanted) ?? list[0])?.id ?? null);
  const cameraId = pick(devices.cameras, settings.camera);
  return {
    sourceKind: sourceKind as CaptureConfig["sourceKind"],
    sourceId: Number(id),
    cameraId,
    micId: cameraId ? pick(devices.microphones, settings.mic) : null,
    height: settings.height,
    corner: settings.corner,
    webcamSize: settings.webcamSize,
  };
}

function Field(props: {
  label: string;
  value: string | number;
  onChange: (value: string) => void;
  disabled?: boolean;
  children: ReactNode;
}) {
  return (
    <label className="block space-y-1 text-sm">
      <span>{props.label}</span>
      <select
        value={props.value}
        disabled={props.disabled}
        onChange={(e) => props.onChange(e.target.value)}
        className="border-input bg-card focus-visible:ring-ring h-11 w-full rounded-md border px-3 outline-none focus-visible:ring-2 disabled:opacity-50"
      >
        {props.children}
      </select>
    </label>
  );
}

export function RecordingPage({ capture }: { capture: CaptureControls }) {
  const devices = useAsync(listDevices);
  const [settings, setSettings] = useState(savedSettings);
  const [title, setTitle] = useState("");
  const { state, stop } = capture;
  const recording = state.phase === "recording" || state.phase === "paused";
  const busy = state.phase === "starting" || state.phase === "stopping";
  const previewing = state.phase === "preview";

  useEffect(() => localStorage.setItem(STORAGE, JSON.stringify(settings)), [settings]);

  if (devices.error) {
    return (
      <Page title="Enregistrement" description="Configurez votre capture.">
        <ErrorState error={devices.error} onRetry={devices.reload} />
      </Page>
    );
  }
  if (!devices.data) {
    return (
      <Page title="Enregistrement" description="Configurez votre capture.">
        <LoadingState label="Recherche des périphériques" />
      </Page>
    );
  }

  const { displays, windows, cameras, microphones } = devices.data;
  const config = toConfig(settings, devices.data);

  /** Changer un réglage relance l'aperçu s'il est actif. */
  function change(patch: Partial<Settings>) {
    const next = { ...settings, ...patch };
    setSettings(next);
    const updated = toConfig(next, devices.data!);
    const restart = "source" in patch || "camera" in patch || "mic" in patch || "height" in patch;
    if (previewing && updated && restart) void capture.preview(updated);
  }

  return (
    <Page title="Enregistrement" description="Écran, webcam et microphone.">
      <div className="grid grid-cols-[18rem_1fr] items-start gap-6">
        <fieldset disabled={recording || busy} className="space-y-3">
          <label className="block space-y-1 text-sm">
            <span>Nom du cours</span>
            <Input value={title} maxLength={120} onChange={(e) => setTitle(e.target.value)} />
          </label>
          <Field
            label="Écran ou fenêtre"
            value={config ? `${config.sourceKind}:${config.sourceId}` : ""}
            onChange={(source) => change({ source })}
          >
            {!config && <option value="">Choisissez une source</option>}
            {displays.map((d) => (
              <option key={`d${d.id}`} value={`display:${d.id}`}>
                {d.name}
              </option>
            ))}
            {windows.map((w) => (
              <option key={`w${w.id}`} value={`window:${w.id}`}>
                {w.name}
              </option>
            ))}
          </Field>
          {!config && (
            <p role="alert" className="text-warning text-xs">
              La fenêtre choisie n'est plus disponible.
            </p>
          )}
          <Field
            label="Webcam"
            value={config?.cameraId ?? "none"}
            onChange={(camera) => change({ camera })}
          >
            {cameras.map((c) => (
              <option key={c.id} value={c.id}>
                {c.name}
              </option>
            ))}
            <option value="none">Aucune</option>
          </Field>
          <Field
            label="Microphone"
            value={config?.micId ?? "none"}
            disabled={!config?.cameraId}
            onChange={(mic) => change({ mic })}
          >
            {microphones.map((m) => (
              <option key={m.id} value={m.id}>
                {m.name}
              </option>
            ))}
            <option value="none">Aucun</option>
          </Field>
          <Field
            label="Qualité (30 images/s)"
            value={settings.height}
            onChange={(height) => change({ height: height === "720" ? 720 : 1080 })}
          >
            <option value={1080}>1080p</option>
            <option value={720}>720p</option>
          </Field>
          <Field
            label="Position de la webcam"
            value={settings.corner}
            onChange={(corner) => change({ corner: corner as Corner })}
          >
            <option value="bottom-right">En bas à droite</option>
            <option value="bottom-left">En bas à gauche</option>
            <option value="top-right">En haut à droite</option>
            <option value="top-left">En haut à gauche</option>
          </Field>
          <label className="block space-y-1 text-sm">
            <span>Taille de la webcam : {Math.round(settings.webcamSize * 100)} %</span>
            <input
              type="range"
              min={0.1}
              max={0.4}
              step={0.01}
              value={settings.webcamSize}
              onChange={(e) => change({ webcamSize: Number(e.target.value) })}
              className="accent-primary w-full"
            />
          </label>
          <Button type="button" variant="ghost" size="sm" onClick={devices.reload}>
            <RefreshCw aria-hidden />
            Actualiser les périphériques
          </Button>
        </fieldset>

        <div className="space-y-4">
          <Preview state={state} corner={settings.corner} webcamSize={settings.webcamSize} />
          <MicLevel level={state.level} />
          {state.error && (
            <p role="alert" className="text-destructive text-sm">
              {state.error}
            </p>
          )}
          <p role="status" className="flex h-8 items-center gap-2 text-sm">
            {recording && (
              <>
                <Circle
                  aria-hidden
                  className={
                    state.phase === "recording"
                      ? "fill-destructive text-destructive size-3"
                      : "text-warning size-3"
                  }
                />
                {state.phase === "recording" ? "Enregistrement" : "En pause"}
                <span className="text-2xl font-semibold tabular-nums">
                  {formatDuration(Math.floor(state.elapsed) * 1000)}
                </span>
              </>
            )}
            {state.phase === "starting" && "Préparation de la capture…"}
            {state.phase === "stopping" && "Finalisation des fichiers…"}
          </p>
          <div className="flex flex-wrap gap-3">
            {recording ? (
              <>
                {state.phase === "recording" ? (
                  <Button variant="secondary" onClick={() => void capture.pause()}>
                    <Pause aria-hidden />
                    Pause
                  </Button>
                ) : (
                  <Button variant="secondary" onClick={() => void capture.resume()}>
                    <Play aria-hidden />
                    Reprendre
                  </Button>
                )}
                <Button onClick={() => void stop()}>
                  <Square aria-hidden />
                  Terminer
                </Button>
              </>
            ) : (
              <>
                <Button
                  disabled={busy || !config || !title.trim()}
                  onClick={() => void capture.record(config!, title)}
                >
                  <Circle aria-hidden />
                  Commencer l'enregistrement
                </Button>
                {previewing ? (
                  <Button variant="secondary" onClick={() => void stop()}>
                    Couper l'aperçu
                  </Button>
                ) : (
                  <Button
                    variant="secondary"
                    disabled={busy || !config}
                    onClick={() => void capture.preview(config!)}
                  >
                    <Eye aria-hidden />
                    Activer l'aperçu
                  </Button>
                )}
              </>
            )}
          </div>
          {!title.trim() && !recording && (
            <p className="text-muted-foreground text-xs">
              Donnez un nom au cours pour pouvoir enregistrer.
            </p>
          )}
        </div>
      </div>
    </Page>
  );
}
