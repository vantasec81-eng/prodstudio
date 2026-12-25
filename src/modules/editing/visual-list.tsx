import { useRef, useState } from "react";
import { Check, ImagePlus, Pencil, Sparkles, Trash2, X } from "lucide-react";
import { toast } from "sonner";
import { LoadingState } from "@/components/feedback/states";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { formatDuration } from "@/services/format";
import { cancelAnalysis } from "@/services/ipc";
import type { JobControls } from "@/services/use-job";
import type { Visual, VisualItem, VisualPosition } from "@/types/app";
import { importImage } from "./visual-engine";
import { VisualImage } from "./visual-preview";

export type VisualsJob = JobControls<[instruction: string]>;

const KINDS = {
  flow: "Schéma en étapes",
  tree: "Organigramme",
  timeline: "Frise chronologique",
  comparison: "Comparaison",
  cards: "Infographie",
};

const POSITIONS: [VisualPosition, string][] = [
  ["right", "À droite"],
  ["left", "À gauche"],
  ["full", "Grand, au centre"],
];

/** Champ enregistré quand on le quitte. */
function Field(props: { value: string; label: string; max: number; onSave: (v: string) => void }) {
  return (
    <Input
      key={props.value}
      defaultValue={props.value}
      maxLength={props.max}
      aria-label={props.label}
      placeholder={props.label}
      onBlur={(e) => {
        const value = e.target.value.trim();
        if (value !== props.value) props.onSave(value);
      }}
    />
  );
}

function VisualCard(props: {
  visual: Visual;
  size: { width: number; height: number };
  duration: number;
  onSeek: (seconds: number) => void;
  onChange: (patch: Partial<Visual>) => void;
  onRemove: () => void;
}) {
  const { visual, size } = props;
  const [editing, setEditing] = useState(false);
  const item = (index: number, patch: Partial<VisualItem>) =>
    props.onChange({
      items: visual.items.map((it, i) => (i === index ? { ...it, ...patch } : it)),
    });
  const number = (field: "start" | "duration", raw: string) => {
    const [min, max] = field === "start" ? [0, props.duration - 0.1] : [2, 30];
    const value = Math.max(min, Math.min(max, Number(raw)));
    if (Number.isFinite(value) && value !== visual[field]) props.onChange({ [field]: value });
  };
  return (
    <li className="space-y-2 rounded-md border p-3 text-sm">
      <button
        type="button"
        onClick={() => props.onSeek(visual.start + 0.5)}
        aria-label={`Voir « ${visual.title} » sur la vidéo`}
        className="focus-visible:ring-ring block w-full rounded outline-none focus-visible:ring-2"
      >
        <VisualImage visual={visual} {...size} className="w-full rounded" />
      </button>
      <p className="font-medium">
        {visual.image ? "Image importée" : KINDS[visual.kind]} ·{" "}
        {formatDuration(visual.start * 1000)}
      </p>
      {visual.reason && <p>{visual.reason}</p>}
      {visual.quote && <p className="text-muted-foreground">« {visual.quote} »</p>}
      {visual.warnings.map((warning) => (
        <p key={warning} role="alert" className="text-warning">
          {warning}
        </p>
      ))}
      <div className="flex flex-wrap items-center gap-2">
        {(["start", "duration"] as const).map((field) => (
          <label key={field} className="flex items-center gap-1">
            {field === "start" ? "à" : "durée"}
            <Input
              key={visual[field]}
              type="number"
              step={0.5}
              defaultValue={visual[field]}
              onBlur={(e) => number(field, e.target.value)}
              className="w-20"
            />
          </label>
        ))}
      </div>
      <div className="flex flex-wrap items-center gap-2">
        <select
          aria-label="Position"
          value={visual.position}
          onChange={(e) => props.onChange({ position: e.target.value as VisualPosition })}
          className="border-input bg-card h-9 rounded-md border px-2"
        >
          {POSITIONS.map(([value, label]) => (
            <option key={value} value={value}>
              {label}
            </option>
          ))}
        </select>
        <label className="flex items-center gap-2">
          <input
            type="checkbox"
            checked={visual.zoom}
            onChange={(e) => props.onChange({ zoom: e.target.checked })}
            className="accent-primary size-4"
          />
          Zoom léger
        </label>
        {!visual.image && visual.items.length > 1 && (
          <label className="flex items-center gap-2">
            <input
              type="checkbox"
              checked={visual.reveal}
              onChange={(e) => props.onChange({ reveal: e.target.checked })}
              className="accent-primary size-4"
            />
            Apparition progressive (sans zoom)
          </label>
        )}
      </div>
      {editing && !visual.image && (
        <div className="space-y-2">
          <Field
            label="Titre"
            max={60}
            value={visual.title}
            onSave={(title) => title && props.onChange({ title })}
          />
          {visual.items.map((it, i) => (
            <div key={i} className="space-y-1 border-l pl-2">
              <Field
                label={`Élément ${i + 1}`}
                max={40}
                value={it.label}
                onSave={(label) => label && item(i, { label })}
              />
              <Field
                label="Précision"
                max={90}
                value={it.detail}
                onSave={(detail) => item(i, { detail })}
              />
            </div>
          ))}
        </div>
      )}
      <div className="flex flex-wrap gap-2">
        <Button
          size="sm"
          variant={visual.status === "accepted" ? "default" : "secondary"}
          aria-pressed={visual.status === "accepted"}
          onClick={() => props.onChange({ status: "accepted" })}
        >
          <Check aria-hidden />
          {visual.status === "accepted" ? "Accepté" : "Accepter"}
        </Button>
        {!visual.image && (
          <Button
            size="sm"
            variant="secondary"
            aria-expanded={editing}
            onClick={() => setEditing((value) => !value)}
          >
            <Pencil aria-hidden />
            Modifier
          </Button>
        )}
        <Button
          size="sm"
          variant="secondary"
          aria-pressed={visual.status === "rejected"}
          onClick={() => props.onChange({ status: "rejected" })}
        >
          <X aria-hidden />
          Refuser
        </Button>
        {visual.origin === "image" && (
          <Button size="sm" variant="ghost" aria-label="Supprimer" onClick={props.onRemove}>
            <Trash2 aria-hidden />
          </Button>
        )}
      </div>
    </li>
  );
}

export function VisualList(props: {
  courseId: string;
  visuals: Visual[];
  reply: string;
  hasText: boolean;
  job: VisualsJob;
  size: { width: number; height: number } | undefined;
  duration: number;
  time: number;
  onSeek: (seconds: number) => void;
  onAdd: (visual: Visual) => void;
  onChange: (id: string, patch: Partial<Visual>) => void;
  onRemove: (id: string) => void;
}) {
  const { job, courseId, size } = props;
  const [instruction, setInstruction] = useState("");
  const picker = useRef<HTMLInputElement>(null);
  const thinking = job.current?.courseId === courseId;

  async function addImage(file: File) {
    try {
      props.onAdd({
        id: `image-${Date.now()}`,
        origin: "image",
        key: null,
        status: "accepted",
        zoom: false,
        reveal: false,
        image: await importImage(file),
        start: Math.round(props.time * 10) / 10,
        duration: 6,
        position: "right",
        kind: "cards",
        title: file.name.slice(0, 60),
        columns: [],
        items: [],
        reason: "",
        quote: "",
        warnings: [],
      });
    } catch (reason) {
      toast.error("Image non ajoutée", { description: (reason as Error).message });
    }
  }

  return (
    <div className="space-y-3 text-sm">
      <textarea
        value={instruction}
        onChange={(e) => setInstruction(e.target.value)}
        maxLength={2000}
        rows={2}
        aria-label="Précision pour Claude (facultatif)"
        placeholder="Facultatif : ex. un schéma pour l'installation"
        className="border-input bg-background focus-visible:ring-ring w-full resize-none rounded-md border p-2 outline-none focus-visible:ring-2"
      />
      {thinking ? (
        <div className="space-y-2">
          <LoadingState label="Claude prépare les visuels" />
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
          Proposer des visuels
        </Button>
      )}
      <p className="text-muted-foreground text-xs">
        {props.hasText
          ? "Envoie le texte du cours à Claude (jamais la vidéo) et consomme votre quota."
          : "Transcrivez d'abord la vidéo (onglet Claude)."}
      </p>
      <Button variant="secondary" size="sm" onClick={() => picker.current?.click()}>
        <ImagePlus aria-hidden />
        Importer une image ici
      </Button>
      <input
        ref={picker}
        type="file"
        accept="image/png,image/jpeg,image/svg+xml,image/webp"
        className="hidden"
        onChange={(e) => {
          const file = e.target.files?.[0];
          if (file) void addImage(file);
          e.target.value = "";
        }}
      />
      {props.reply && <p className="bg-secondary rounded-md p-2">{props.reply}</p>}
      {size && (
        <ul className="space-y-3">
          {props.visuals.map((visual) => (
            <VisualCard
              key={visual.id}
              visual={visual}
              size={size}
              duration={props.duration}
              onSeek={props.onSeek}
              onChange={(patch) => props.onChange(visual.id, patch)}
              onRemove={() => props.onRemove(visual.id)}
            />
          ))}
        </ul>
      )}
    </div>
  );
}
