import { Mic, MonitorPlay } from "lucide-react";
import type { Corner } from "@/types/app";
import { cn } from "cn";
import type { CaptureState } from "./use-capture";

const CORNERS: Record<Corner, string> = {
  "top-left": "top-3 left-3",
  "top-right": "top-3 right-3",
  "bottom-left": "bottom-3 left-3",
  "bottom-right": "right-3 bottom-3",
};

/** Écran capturé avec la webcam à sa future place. */
export function Preview(props: { state: CaptureState; corner: Corner; webcamSize: number }) {
  const { screen, camera } = props.state;
  return (
    <div className="bg-card relative flex aspect-video items-center justify-center overflow-hidden rounded-2xl border">
      {screen ? (
        <img src={screen} alt="Aperçu de la source capturée" className="size-full object-contain" />
      ) : (
        <p className="text-muted-foreground flex flex-col items-center gap-2 text-sm">
          <MonitorPlay aria-hidden className="size-8" />
          Aperçu désactivé
        </p>
      )}
      {camera && (
        <img
          src={camera}
          alt="Aperçu de la webcam"
          style={{ width: `${props.webcamSize * 100}%` }}
          className={cn("absolute rounded-xl border shadow-md", CORNERS[props.corner])}
        />
      )}
    </div>
  );
}

/** Niveau du micro : barre et valeur, de -60 dB (silence) à 0 dB. */
export function MicLevel({ level }: { level: number | null }) {
  const percent = level === null ? 0 : Math.max(0, Math.min(100, ((level + 60) / 60) * 100));
  return (
    <div className="flex items-center gap-3 text-xs">
      <Mic aria-hidden className="size-4 shrink-0" />
      <div
        role="meter"
        aria-label="Niveau du microphone"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(percent)}
        className="bg-secondary h-2 flex-1 overflow-hidden rounded-full"
      >
        <div className="bg-primary h-full" style={{ width: `${percent}%` }} />
      </div>
      <span className="text-muted-foreground w-14 text-right">
        {level === null ? "—" : `${Math.round(level)} dB`}
      </span>
    </div>
  );
}
