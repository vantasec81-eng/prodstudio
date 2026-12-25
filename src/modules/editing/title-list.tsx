import { Check, Plus, Trash2, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { Title } from "@/types/app";

export function TitleList(props: {
  titles: Title[];
  duration: number;
  onAdd: () => void;
  onSeek: (seconds: number) => void;
  onChange: (id: string, patch: Partial<Title>) => void;
  onRemove: (id: string) => void;
}) {
  const number = (title: Title, field: "start" | "duration", raw: string) => {
    const [min, max] = field === "start" ? [0, props.duration - 0.1] : [1, 15];
    const value = Math.max(min, Math.min(max, Number(raw)));
    if (Number.isFinite(value) && value !== title[field]) {
      props.onChange(title.id, { [field]: value });
    }
  };
  return (
    <div className="space-y-2 text-sm">
      <Button size="sm" variant="secondary" onClick={props.onAdd}>
        <Plus aria-hidden />
        Titre ici
      </Button>
      <ul className="space-y-2">
        {props.titles.map((title) => (
          <li key={title.id} className="space-y-2 rounded-md border p-3">
            <Input
              key={title.text}
              defaultValue={title.text}
              maxLength={80}
              aria-label="Texte du titre"
              onBlur={(e) => {
                const text = e.target.value.trim();
                if (text && text !== title.text) props.onChange(title.id, { text });
                else e.target.value = title.text;
              }}
            />
            <div className="flex items-center gap-2">
              {(["start", "duration"] as const).map((field) => (
                <label key={field} className="flex items-center gap-1">
                  {field === "start" ? "à" : "durée"}
                  <Input
                    key={title[field]}
                    type="number"
                    step={0.5}
                    defaultValue={title[field]}
                    onBlur={(e) => number(title, field, e.target.value)}
                    className="w-20"
                  />
                </label>
              ))}
              <Button size="sm" variant="ghost" onClick={() => props.onSeek(title.start)}>
                Voir
              </Button>
            </div>
            <div className="flex items-center gap-2">
              <Button
                size="sm"
                variant={title.status === "accepted" ? "default" : "secondary"}
                aria-pressed={title.status === "accepted"}
                onClick={() => props.onChange(title.id, { status: "accepted" })}
              >
                <Check aria-hidden />
                {title.status === "accepted" ? "Affiché" : "Afficher"}
              </Button>
              <Button
                size="sm"
                variant="secondary"
                aria-pressed={title.status === "rejected"}
                onClick={() => props.onChange(title.id, { status: "rejected" })}
              >
                <X aria-hidden />
                Masquer
              </Button>
              {title.origin === "manual" && (
                <Button
                  size="sm"
                  variant="ghost"
                  aria-label="Supprimer le titre"
                  onClick={() => props.onRemove(title.id)}
                >
                  <Trash2 aria-hidden />
                </Button>
              )}
            </div>
          </li>
        ))}
      </ul>
    </div>
  );
}
