import { Check, Trash2, X } from "lucide-react";
import { cn } from "cn";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { Cut, TranscriptLine } from "@/types/app";

/** Texte prononcé pendant la coupe : ce qui disparaîtra. */
const removedText = (cut: Cut, lines: TranscriptLine[]) =>
  lines
    .filter((line) => line.end > cut.start && line.start < cut.end)
    .map((line) => line.text)
    .join(" ");

export function CutList(props: {
  cuts: Cut[];
  lines: TranscriptLine[];
  duration: number;
  selected: string | null;
  onSelect: (cut: Cut) => void;
  onChange: (id: string, patch: Partial<Cut>) => void;
  onRemove: (id: string) => void;
}) {
  if (props.cuts.length === 0) {
    return (
      <p className="text-muted-foreground text-sm">
        Aucune coupe. Glissez la souris sur la ligne de temps pour choisir un passage, puis cliquez
        sur « Couper ».
      </p>
    );
  }
  return (
    <ul className="space-y-2">
      {props.cuts.map((cut) => {
        const removed = removedText(cut, props.lines);
        return (
          <li
            key={cut.id}
            className={cn(
              "space-y-2 rounded-md border p-3 text-sm",
              props.selected === cut.id && "border-primary",
            )}
          >
            <button
              type="button"
              onClick={() => props.onSelect(cut)}
              className="focus-visible:ring-ring w-full rounded text-left outline-none focus-visible:ring-2"
            >
              <span className="font-medium tabular-nums">
                {cut.start.toFixed(1)} s → {cut.end.toFixed(1)} s
              </span>
              <span className="text-muted-foreground float-right text-xs">
                {cut.origin === "claude"
                  ? `Claude ${Math.round((cut.confidence ?? 0) * 100)} %`
                  : "Manuelle"}
              </span>
              {cut.reason && <span className="mt-1 block">{cut.reason}</span>}
              {cut.impact && <span className="text-muted-foreground block">{cut.impact}</span>}
              <span className="text-muted-foreground block">
                {removed ? `« ${removed} »` : "Aucune parole"}
              </span>
            </button>
            {props.selected === cut.id && (
              <div className="flex items-center gap-2">
                {(["start", "end"] as const).map((edge) => (
                  <Input
                    key={`${edge}-${cut[edge]}`}
                    type="number"
                    step={0.1}
                    min={0}
                    max={props.duration}
                    aria-label={edge === "start" ? "Début (secondes)" : "Fin (secondes)"}
                    defaultValue={cut[edge].toFixed(1)}
                    onBlur={(e) => {
                      const value = Math.max(0, Math.min(props.duration, Number(e.target.value)));
                      const next = { ...cut, [edge]: value };
                      if (value !== cut[edge] && next.end - next.start >= 0.1) {
                        props.onChange(cut.id, { [edge]: value });
                      } else {
                        e.target.value = cut[edge].toFixed(1);
                      }
                    }}
                    className="w-24"
                  />
                ))}
              </div>
            )}
            <div className="flex items-center gap-2">
              <Button
                size="sm"
                variant={cut.status === "accepted" ? "default" : "secondary"}
                aria-pressed={cut.status === "accepted"}
                onClick={() => props.onChange(cut.id, { status: "accepted" })}
              >
                <Check aria-hidden />
                {cut.status === "accepted" ? "Coupée" : "Couper"}
              </Button>
              <Button
                size="sm"
                variant="secondary"
                aria-pressed={cut.status === "rejected"}
                onClick={() => props.onChange(cut.id, { status: "rejected" })}
              >
                <X aria-hidden />
                Garder
              </Button>
              {cut.origin === "manual" && (
                <Button
                  size="sm"
                  variant="ghost"
                  aria-label="Supprimer la coupe"
                  onClick={() => props.onRemove(cut.id)}
                >
                  <Trash2 aria-hidden />
                </Button>
              )}
            </div>
          </li>
        );
      })}
    </ul>
  );
}
