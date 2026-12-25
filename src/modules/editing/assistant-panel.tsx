import { useState } from "react";
import { FileText, Send, Sparkles } from "lucide-react";
import { ProgressBar } from "@/components/feedback/progress-bar";
import { LoadingState } from "@/components/feedback/states";
import { Button } from "@/components/ui/button";
import { cancelAnalysis } from "@/services/ipc";
import type { JobControls } from "@/services/use-job";
import type { Turn } from "@/types/app";

const IDEAS = [
  "Retire les hésitations, erreurs et répétitions",
  "Retire les longs silences inutiles",
  "Ajoute un titre à chaque partie",
  "Fais une version plus courte sans perdre l'essentiel",
];

export interface Assistant {
  turns: Turn[];
  ask: JobControls<[instruction: string]>;
  transcription: JobControls<[model: string]>;
  /** Meilleur modèle disponible, ou chaîne vide. */
  model: string;
  hasText: boolean;
}

export function AssistantPanel({
  courseId,
  turns,
  ask,
  transcription,
  model,
  hasText,
}: Assistant & { courseId: string }) {
  const [draft, setDraft] = useState("");
  const thinking = ask.current?.courseId === courseId;

  if (!hasText) {
    const running = transcription.current?.courseId === courseId;
    return (
      <div className="space-y-3 text-sm">
        <p>
          Claude monte à partir du texte de la vidéo. Transcrivez-la d'abord : cela se fait sur ce
          Mac.
        </p>
        {running ? (
          <ProgressBar label="Transcription" value={transcription.current!.progress} />
        ) : (
          <Button
            disabled={!model || !!transcription.current}
            onClick={() => transcription.start(courseId, model)}
          >
            <FileText aria-hidden />
            Transcrire la vidéo
          </Button>
        )}
      </div>
    );
  }

  function send(instruction: string) {
    if (!instruction.trim() || ask.current) return;
    ask.start(courseId, instruction);
    setDraft("");
  }

  return (
    <div className="flex h-full flex-col gap-3 text-sm">
      <div className="min-h-0 flex-1 space-y-3 overflow-y-auto">
        {turns.length === 0 && (
          <p className="text-muted-foreground">
            Dites à Claude ce que vous voulez. Ses coupes et ses titres apparaissent sur la ligne de
            temps ; vous les acceptez ou les refusez.
          </p>
        )}
        {turns.map((turn, i) => (
          <div key={i} className="space-y-1">
            <p className="bg-accent ml-6 rounded-md p-2">{turn.instruction}</p>
            <div className="bg-secondary mr-6 rounded-md p-2">
              <p className="whitespace-pre-wrap">{turn.reply}</p>
              <p className="text-muted-foreground mt-1 text-xs">
                {turn.cuts} coupe(s), {turn.titles} titre(s)
                {turn.rejected > 0 && ` · ${turn.rejected} écartée(s) car invalides`}
              </p>
            </div>
          </div>
        ))}
        {thinking && <LoadingState label="Claude réfléchit" />}
        <div className="flex flex-wrap gap-1">
          {IDEAS.map((idea) => (
            <Button
              key={idea}
              size="sm"
              variant="secondary"
              className="h-auto py-1 text-left text-xs whitespace-normal"
              disabled={!!ask.current}
              onClick={() => setDraft(idea)}
            >
              {idea}
            </Button>
          ))}
        </div>
      </div>

      <textarea
        value={draft}
        onChange={(e) => setDraft(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter" && !e.shiftKey) {
            e.preventDefault();
            send(draft);
          }
        }}
        maxLength={2000}
        rows={3}
        aria-label="Votre demande à Claude"
        placeholder="Ex. : coupe le passage où mon téléphone sonne"
        className="border-input bg-background focus-visible:ring-ring w-full resize-none rounded-md border p-2 outline-none focus-visible:ring-2"
      />
      {thinking ? (
        <Button variant="secondary" onClick={() => void cancelAnalysis()}>
          Annuler
        </Button>
      ) : (
        <Button disabled={!draft.trim() || !!ask.current} onClick={() => send(draft)}>
          <Send aria-hidden />
          Envoyer à Claude
        </Button>
      )}
      <p className="text-muted-foreground flex gap-1 text-xs">
        <Sparkles aria-hidden className="size-3 shrink-0" />
        Envoi du texte, des silences et du montage en cours (jamais la vidéo). Consomme votre quota
        Claude.
      </p>
    </div>
  );
}
