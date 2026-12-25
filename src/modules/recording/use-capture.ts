import { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { toast } from "sonner";
import * as ipc from "@/services/ipc";
import type { AppError, CaptureConfig, CaptureEvent } from "@/types/app";

export type Phase = "idle" | "starting" | "preview" | "recording" | "paused" | "stopping";

export interface CaptureState {
  phase: Phase;
  /** Vrai pour un aperçu (rien n'est écrit), y compris pendant son démarrage. */
  previewOnly: boolean;
  elapsed: number;
  /** Niveau du micro en décibels, `null` tant qu'aucune mesure n'est arrivée. */
  level: number | null;
  screen?: string;
  camera?: string;
  error?: string;
}

const IDLE: CaptureState = { phase: "idle", previewOnly: false, elapsed: 0, level: null };

function reduce(state: CaptureState, event: CaptureEvent): CaptureState {
  switch (event.type) {
    case "state":
      return { ...state, phase: event.state, error: undefined };
    case "tick":
      return { ...state, elapsed: event.elapsed, level: event.level ?? state.level };
    case "frame":
      return { ...state, [event.source]: `data:image/jpeg;base64,${event.jpeg}` };
    case "error":
      return { ...IDLE, error: event.message };
    default:
      return state;
  }
}

/** Vit au niveau de l'application : l'enregistrement continue quand on change de page. */
export function useCapture(onRecorded: (courseId: string) => void) {
  const [state, setState] = useState<CaptureState>(IDLE);
  const courseId = useRef<string>(undefined);

  useEffect(() => {
    const unlisten = listen<CaptureEvent>("capture", ({ payload }) => {
      if (payload.type === "warning") toast.warning(payload.message);
      if (payload.type === "error") {
        toast.error("Capture interrompue", { description: payload.message });
      }
      setState((current) => reduce(current, payload));
    });
    return () => {
      void unlisten.then((stop) => stop());
    };
  }, []);

  async function attempt(previewOnly: boolean, action: () => Promise<unknown>) {
    setState({ ...IDLE, phase: "starting", previewOnly });
    try {
      await action();
    } catch (reason) {
      setState({ ...IDLE, error: (reason as AppError).message });
    }
  }

  const report = (reason: AppError) =>
    toast.error("Action impossible", { description: reason.message });

  return {
    state,
    preview: (config: CaptureConfig) => attempt(true, () => ipc.startPreview(config)),
    record: (config: CaptureConfig, title: string) =>
      attempt(false, async () => {
        courseId.current = await ipc.startRecording(config, title);
      }),
    pause: () => ipc.pauseRecording().catch(report),
    resume: () => ipc.resumeRecording().catch(report),
    async stop() {
      const wasRecording = state.phase === "recording" || state.phase === "paused";
      setState((current) => ({ ...current, phase: "stopping" }));
      try {
        await ipc.stopCapture();
        if (wasRecording && courseId.current) {
          toast.success("Enregistrement sauvegardé");
          onRecorded(courseId.current);
        }
      } catch (reason) {
        report(reason as AppError);
      }
      // Une erreur arrivée pendant l'arrêt reste affichée.
      setState((current) => ({ ...IDLE, error: current.error }));
    },
  };
}

export type CaptureControls = ReturnType<typeof useCapture>;
