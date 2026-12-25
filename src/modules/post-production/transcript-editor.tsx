import { useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { formatDuration } from "@/services/format";
import { correctTranscript } from "@/services/ipc";
import type { AppError, TranscriptLine } from "@/types/app";

/** Chaque correction est enregistrée dès qu'on quitte le champ. */
export function TranscriptEditor(props: {
  courseId: string;
  lines: TranscriptLine[];
  onSeek: (seconds: number) => void;
}) {
  const [saved, setSaved] = useState(() => props.lines.map((line) => line.text));
  const [status, setStatus] = useState("");

  function save(index: number, text: string) {
    if (text.trim() === saved[index]) return;
    setStatus("Enregistrement…");
    correctTranscript(props.courseId, index, text).then(
      () => {
        setSaved((current) => current.map((old, i) => (i === index ? text.trim() : old)));
        setStatus("Correction enregistrée");
      },
      (reason: AppError) => {
        setStatus("Correction non enregistrée");
        toast.error("Correction non enregistrée", { description: reason.message });
      },
    );
  }

  return (
    <div className="space-y-2">
      <p role="status" className="text-muted-foreground h-4 text-xs">
        {status}
      </p>
      <ul className="space-y-2">
        {props.lines.map((line, index) => (
          <li key={index} className="flex items-start gap-3">
            <Button
              variant="secondary"
              size="sm"
              className="w-16 shrink-0 tabular-nums"
              aria-label={`Lire à partir de ${formatDuration(line.start * 1000)}`}
              onClick={() => props.onSeek(line.start)}
            >
              {formatDuration(line.start * 1000)}
            </Button>
            <textarea
              defaultValue={line.text}
              rows={2}
              aria-label={`Texte à ${formatDuration(line.start * 1000)}`}
              onBlur={(e) => save(index, e.target.value)}
              className="border-input bg-card focus-visible:ring-ring min-h-8 w-full resize-y rounded-md border p-2 text-sm outline-none focus-visible:ring-2"
            />
          </li>
        ))}
      </ul>
    </div>
  );
}
