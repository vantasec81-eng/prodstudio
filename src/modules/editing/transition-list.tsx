import { useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { Check, Eye, Plus, Sparkles, Trash2, X } from "lucide-react";
import { toast } from "sonner";
import { LoadingState } from "@/components/feedback/states";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { formatDuration } from "@/services/format";
import { cancelAnalysis, previewTransition } from "@/services/ipc";
import type { JobControls } from "@/services/use-job";
import type { AppError, Cut, Look, Transition, TransitionAudio, TransitionKind } from "@/types/app";

export type TransitionsJob = JobControls<[instruction: string]>;

const KINDS: [TransitionKind, string][] = [
  ["cut", "Coupe franche"],
  ["fade_in", "Ouverture en fondu"],
  ["fade_out", "Fermeture en fondu"],
  ["dissolve", "Fondu enchaîné"],
  ["slide", "Glissement"],
  ["wipe", "Volet"],
  ["zoom_in", "Zoom avant"],
  ["zoom_out", "Zoom arrière"],
];

const SOUNDS: [TransitionAudio, string][] = [
  ["keep", "Voix intacte"],
  ["fade", "Fondu du son"],
  ["duck", "Son abaissé"],
];

function Select<T extends string>(props: {
  label: string;
  value: T;
  options: [T, string][];
  onChange: (value: T) => void;
}) {
  return (
    <select
      aria-label={props.label}
      value={props.value}
      onChange={(e) => props.onChange(e.target.value as T)}
      className="border-input bg-card h-9 rounded-md border px-2"
    >
      {props.options.map(([value, label]) => (
        <option key={value} value={value}>
          {label}
        </option>
      ))}
    </select>
  );
}

function TransitionCard(props: {
  courseId: string;
  transition: Transition;
  cuts: Cut[];
  look: Look;
  duration: number;
  onSeek: (seconds: number) => void;
  onChange: (patch: Partial<Transition>) => void;
  onRemove: () => void;
}) {
  const { transition: t } = props;
  const [clip, setClip] = useState<{ made: string; path: string }>();
  const [rendering, setRendering] = useState(false);
  // Un aperçu ne vaut que pour les réglages avec lesquels il a été rendu.
  const settings = JSON.stringify([
    t.start,
    t.kind,
    t.duration,
    t.audio,
    props.look,
    props.cuts.filter((c) => c.status === "accepted").map((c) => [c.start, c.end]),
  ]);

  async function preview() {
    setRendering(true);
    try {
      const path = await previewTransition(props.courseId, props.cuts, t, props.look);
      setClip({ made: settings, path });
    } catch (reason) {
      toast.error("Aperçu impossible", { description: (reason as AppError).message });
    } finally {
      setRendering(false);
    }
  }

  const number = (field: "start" | "duration", raw: string) => {
    const [min, max] = field === "start" ? [0, props.duration] : [0.2, 2];
    const value = Math.max(min, Math.min(max, Number(raw)));
    if (Number.isFinite(value) && value !== t[field]) props.onChange({ [field]: value });
  };

  return (
    <li className="space-y-2 rounded-md border p-3 text-sm">
      <div className="flex items-center gap-2">
        <Select
          label="Type de transition"
          value={t.kind}
          options={KINDS}
          onChange={(kind) => props.onChange({ kind })}
        />
        <Button size="sm" variant="ghost" onClick={() => props.onSeek(t.start)}>
          {formatDuration(t.start * 1000)}
        </Button>
      </div>
      {t.reason && <p>{t.reason}</p>}
      {t.warnings.map((warning) => (
        <p key={warning} role="alert" className="text-warning">
          {warning}
        </p>
      ))}
      <div className="flex flex-wrap items-center gap-2">
        {(["start", "duration"] as const).map((field) => (
          <label key={field} className="flex items-center gap-1">
            {field === "start" ? "à" : "durée"}
            <Input
              key={t[field]}
              type="number"
              step={field === "start" ? 0.5 : 0.1}
              defaultValue={t[field]}
              onBlur={(e) => number(field, e.target.value)}
              className="w-20"
            />
          </label>
        ))}
        <Select
          label="Son"
          value={t.audio}
          options={SOUNDS}
          onChange={(audio) => props.onChange({ audio })}
        />
      </div>
      {clip?.made === settings && (
        <video
          src={convertFileSrc(clip.path)}
          controls
          autoPlay
          playsInline
          className="w-full rounded border"
        />
      )}
      <div className="flex flex-wrap gap-2">
        <Button size="sm" variant="secondary" disabled={rendering} onClick={() => void preview()}>
          <Eye aria-hidden />
          {rendering ? "Rendu…" : "Aperçu"}
        </Button>
        <Button
          size="sm"
          variant={t.status === "accepted" ? "default" : "secondary"}
          aria-pressed={t.status === "accepted"}
          onClick={() => props.onChange({ status: "accepted" })}
        >
          <Check aria-hidden />
          {t.status === "accepted" ? "Acceptée" : "Accepter"}
        </Button>
        <Button
          size="sm"
          variant="secondary"
          aria-pressed={t.status === "rejected"}
          onClick={() => props.onChange({ status: "rejected" })}
        >
          <X aria-hidden />
          Refuser
        </Button>
        {t.origin === "manual" && (
          <Button size="sm" variant="ghost" aria-label="Supprimer" onClick={props.onRemove}>
            <Trash2 aria-hidden />
          </Button>
        )}
      </div>
    </li>
  );
}

export function TransitionList(props: {
  courseId: string;
  transitions: Transition[];
  cuts: Cut[];
  look: Look;
  reply: string;
  hasText: boolean;
  job: TransitionsJob;
  duration: number;
  onAdd: () => void;
  onSeek: (seconds: number) => void;
  onChange: (id: string, patch: Partial<Transition>) => void;
  onRemove: (id: string) => void;
}) {
  const { job, courseId } = props;
  const [instruction, setInstruction] = useState("");
  const thinking = job.current?.courseId === courseId;
  return (
    <div className="space-y-3 text-sm">
      <textarea
        value={instruction}
        onChange={(e) => setInstruction(e.target.value)}
        maxLength={2000}
        rows={2}
        aria-label="Précision pour Claude (facultatif)"
        placeholder="Facultatif : ex. seulement entre les chapitres"
        className="border-input bg-background focus-visible:ring-ring w-full resize-none rounded-md border p-2 outline-none focus-visible:ring-2"
      />
      {thinking ? (
        <div className="space-y-2">
          <LoadingState label="Analyse des scènes et propositions" />
          <Button variant="secondary" size="sm" onClick={() => void cancelAnalysis()}>
            Annuler
          </Button>
        </div>
      ) : (
        <Button
          disabled={!props.hasText || !!job.current}
          onClick={() => job.start(courseId, instruction)}
        >
          <Sparkles aria-hidden />
          Proposer des transitions
        </Button>
      )}
      <p className="text-muted-foreground text-xs">
        {props.hasText
          ? "Envoie à Claude le texte du cours et les instants des ruptures (jamais la vidéo). Consomme votre quota."
          : "Transcrivez d'abord la vidéo (onglet Claude)."}
      </p>
      <Button variant="secondary" size="sm" onClick={props.onAdd}>
        <Plus aria-hidden />
        Transition ici
      </Button>
      {props.reply && <p className="bg-secondary rounded-md p-2">{props.reply}</p>}
      <ul className="space-y-3">
        {props.transitions.map((transition) => (
          <TransitionCard
            key={transition.id}
            courseId={courseId}
            transition={transition}
            cuts={props.cuts}
            look={props.look}
            duration={props.duration}
            onSeek={props.onSeek}
            onChange={(patch) => props.onChange(transition.id, patch)}
            onRemove={() => props.onRemove(transition.id)}
          />
        ))}
      </ul>
    </div>
  );
}
