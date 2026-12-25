import { Zap } from "lucide-react";
import { ConfirmDialog } from "@/components/feedback/confirm-dialog";
import { LoadingState } from "@/components/feedback/states";
import { Button } from "@/components/ui/button";
import { cancelAnalysis } from "@/services/ipc";
import type { JobControls } from "@/services/use-job";
import type { Look } from "@/types/app";

function Toggle(props: { label: string; checked: boolean; onChange: (value: boolean) => void }) {
  return (
    <label className="flex items-center gap-2">
      <input
        type="checkbox"
        checked={props.checked}
        onChange={(e) => props.onChange(e.target.checked)}
        className="accent-primary size-4"
      />
      {props.label}
    </label>
  );
}

export function StylePanel(props: {
  courseId: string;
  look: Look;
  job: JobControls<[dynamic: boolean]>;
  onChange: (patch: Partial<Look>) => void;
}) {
  const { look, job, courseId } = props;
  return (
    <div className="space-y-4 text-sm">
      {job.current?.courseId === courseId ? (
        <div className="space-y-2">
          <LoadingState label="Transcription puis Claude" />
          <Button variant="secondary" size="sm" onClick={() => void cancelAnalysis()}>
            Annuler
          </Button>
        </div>
      ) : (
        <ConfirmDialog
          title="Préparer un montage Dynamique ?"
          description="Format vertical avec zooms. La vidéo est transcrite mot à mot sur ce Mac, les blancs et les « euh » sont repérés, puis le texte est envoyé à Claude (jamais la vidéo). Vous validez avant l'export. Cela consomme votre quota."
          confirmLabel="Préparer"
          tone="primary"
          onConfirm={() => {
            props.onChange({
              vertical: true,
              punch: true,
              focus: look.vertical ? look.focus : 0.5,
            });
            job.start(courseId, true);
          }}
          trigger={
            <Button disabled={!!job.current}>
              <Zap aria-hidden />
              Montage Dynamique
            </Button>
          }
        />
      )}
      <Toggle
        label="Vertical 9:16"
        checked={look.vertical}
        onChange={(vertical) => props.onChange({ vertical, focus: 0.5 })}
      />
      {look.vertical && (
        <label className="block space-y-1">
          <span>Cadrage (gauche – droite)</span>
          <input
            type="range"
            min={0}
            max={1}
            step={0.05}
            value={look.focus}
            onChange={(e) => props.onChange({ focus: Number(e.target.value) })}
            className="accent-primary w-full"
          />
        </label>
      )}
      <Toggle
        label="Zooms sur le visage"
        checked={look.punch}
        onChange={(punch) => props.onChange({ punch })}
      />
      <p className="text-muted-foreground text-xs">
        Les sous-titres animés se choisissent à l'export. Les zooms et les sous-titres ne se voient
        que dans la vidéo exportée.
      </p>
    </div>
  );
}
