import { useState, type ReactNode } from "react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import type { ExportSettings, Quality, SubtitleMode } from "@/types/app";

const QUALITIES: [Quality, string][] = [
  ["source", "Résolution d'origine"],
  ["1080p", "1080p"],
  ["720p", "720p (fichier plus léger)"],
];

const SUBTITLES: [SubtitleMode, string][] = [
  ["none", "Aucun"],
  ["file", "Fichier SRT séparé"],
  ["track", "Activables dans le lecteur, et fichier SRT"],
  ["burned", "Incrustés dans l'image, et fichier SRT"],
  ["animated", "Animés mot à mot, et fichier SRT"],
];

function Choice<T extends string>(props: {
  label: string;
  value: T;
  options: [T, string][];
  disabled?: boolean;
  onChange: (value: T) => void;
}) {
  return (
    <label className="block space-y-1 text-sm">
      <span>{props.label}</span>
      <select
        value={props.value}
        disabled={props.disabled}
        onChange={(e) => props.onChange(e.target.value as T)}
        className="border-input bg-card h-11 w-full rounded-md border px-3 disabled:opacity-50"
      >
        {props.options.map(([value, label]) => (
          <option key={value} value={value}>
            {label}
          </option>
        ))}
      </select>
    </label>
  );
}

/** Validation de l'utilisateur : rien n'est encodé avant ce dernier clic. */
export function ExportDialog(props: {
  summary: string;
  hasText: boolean;
  /** Propose les sous-titres animés par défaut. */
  animated: boolean;
  trigger: ReactNode;
  onExport: (settings: ExportSettings) => void;
}) {
  const [open, setOpen] = useState(false);
  const [quality, setQuality] = useState<Quality>("source");
  const [chosen, setSubtitles] = useState<SubtitleMode>();
  const subtitles = chosen ?? (props.animated && props.hasText ? "animated" : "none");
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger asChild>{props.trigger}</DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Exporter la vidéo</DialogTitle>
          <DialogDescription>{props.summary}</DialogDescription>
        </DialogHeader>
        <Choice label="Qualité" value={quality} options={QUALITIES} onChange={setQuality} />
        <Choice
          label="Sous-titres"
          value={subtitles}
          options={SUBTITLES}
          disabled={!props.hasText}
          onChange={setSubtitles}
        />
        <p className="text-muted-foreground text-xs">
          {props.hasText
            ? "Les sous-titres reprennent la transcription : corrigez-la dans Post-production avant d'exporter."
            : "Transcrivez la vidéo pour ajouter des sous-titres."}
        </p>
        <DialogFooter>
          <Button
            onClick={() => {
              setOpen(false);
              props.onExport({ quality, subtitles });
            }}
          >
            Créer la vidéo
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
