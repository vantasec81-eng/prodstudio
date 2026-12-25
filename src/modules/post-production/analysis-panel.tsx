import { useCallback, useEffect } from "react";
import { Sparkles } from "lucide-react";
import { ConfirmDialog } from "@/components/feedback/confirm-dialog";
import { ErrorState, LoadingState } from "@/components/feedback/states";
import { Card } from "@/components/layout/page";
import { Button } from "@/components/ui/button";
import { formatDuration } from "@/services/format";
import { cancelAnalysis, claudeStatus, getAnalysis } from "@/services/ipc";
import { useAsync } from "@/services/use-async";
import type { JobControls } from "@/services/use-job";
import type { AnalysisView, Proposal } from "@/types/app";

function Time({ seconds, onSeek }: { seconds: number; onSeek: (s: number) => void }) {
  return (
    <Button variant="secondary" size="sm" className="tabular-nums" onClick={() => onSeek(seconds)}>
      {formatDuration(seconds * 1000)}
    </Button>
  );
}

function Results({ proposal, onSeek }: { proposal: Proposal; onSeek: (s: number) => void }) {
  return (
    <div className="space-y-5 text-sm">
      <p>{proposal.summary}</p>
      {proposal.objectives.length > 0 && (
        <ul className="list-disc pl-5">
          {proposal.objectives.map((objective, i) => (
            <li key={i}>{objective}</li>
          ))}
        </ul>
      )}
      <section className="space-y-2">
        <h3 className="text-base font-medium">Coupes proposées ({proposal.cuts.length})</h3>
        {proposal.cuts.length === 0 && (
          <p className="text-muted-foreground">Aucune coupe proposée.</p>
        )}
        {proposal.cuts.map((cut, i) => (
          <div key={i} className="space-y-1 rounded-md border p-3">
            <p className="flex items-center gap-2">
              <Time seconds={cut.start} onSeek={onSeek} />
              <span aria-hidden>→</span>
              <Time seconds={cut.end} onSeek={onSeek} />
              <span className="text-muted-foreground ml-auto text-xs">
                Confiance {Math.round(cut.confidence * 100)} %
              </span>
            </p>
            <p>{cut.reason}</p>
            {cut.impact && <p className="text-muted-foreground">{cut.impact}</p>}
          </div>
        ))}
      </section>
      <section className="space-y-2">
        <h3 className="text-base font-medium">Chapitres</h3>
        {proposal.chapters.map((chapter, i) => (
          <p key={i} className="flex items-center gap-3">
            <Time seconds={chapter.start} onSeek={onSeek} />
            {chapter.title}
          </p>
        ))}
      </section>
      {proposal.issues.length > 0 && (
        <section className="space-y-2">
          <h3 className="text-base font-medium">Points à vérifier</h3>
          {proposal.issues.map((issue, i) => (
            <div key={i} className="flex items-start gap-3">
              <Time seconds={issue.time} onSeek={onSeek} />
              <p>
                « {issue.quote} » — <span className="text-muted-foreground">{issue.note}</span>
              </p>
            </div>
          ))}
        </section>
      )}
      <section className="space-y-1">
        <h3 className="text-base font-medium">Introduction proposée</h3>
        <p>{proposal.introduction}</p>
        <h3 className="pt-2 text-base font-medium">Conclusion proposée</h3>
        <p>{proposal.conclusion}</p>
      </section>
    </div>
  );
}

function LastJob({ job }: { job: AnalysisView["lastJob"] }) {
  if (!job || job.status === "completed" || job.status === "analyzing") return null;
  const reset = job.detail ? new Date(Number(job.detail) * 1000) : null;
  return (
    <p role="alert" className="text-warning text-sm">
      {job.status === "paused_limit"
        ? `Limite Claude atteinte.${reset ? ` Réinitialisation le ${reset.toLocaleString("fr-FR", { dateStyle: "long", timeStyle: "short" })}.` : ""} Vous pourrez relancer l'analyse.`
        : job.status === "cancelled"
          ? "Dernière analyse annulée."
          : `Dernière analyse échouée : ${job.detail ?? "cause inconnue"}`}
    </p>
  );
}

export function AnalysisPanel(props: {
  courseId: string;
  hasTranscript: boolean;
  job: JobControls<[]>;
  onSeek: (seconds: number) => void;
}) {
  const { courseId, job } = props;
  const load = useCallback(() => getAnalysis(courseId), [courseId]);
  const { data, error, reload } = useAsync(load);
  const claude = useAsync(claudeStatus);
  const running = job.current?.courseId === courseId;
  useEffect(() => {
    if (!running) reload();
  }, [running, reload]);

  const ready = claude.data?.subscription;
  const connection = !claude.data
    ? "Vérification de Claude Code…"
    : !claude.data.installed
      ? "Claude Code n'est pas installé."
      : !ready
        ? "Claude Code n'est pas connecté à un abonnement (claude auth login)."
        : `Claude Code connecté, abonnement ${claude.data.plan}.`;

  return (
    <Card title="Analyse de Claude">
      <p className="text-muted-foreground text-sm">{connection}</p>
      {running ? (
        <div className="space-y-3">
          <LoadingState label="Analyse en cours" />
          <p role="status" className="text-sm">
            Analyse en cours…
          </p>
          <Button variant="secondary" onClick={() => void cancelAnalysis()}>
            Annuler
          </Button>
        </div>
      ) : (
        <ConfirmDialog
          title="Envoyer le texte à Claude ?"
          description="Le titre, la description, la transcription horodatée et les silences de ce cours sont envoyés à Claude avec votre abonnement. La vidéo et le son restent sur ce Mac. L'analyse consomme une partie de votre quota."
          confirmLabel="Envoyer"
          tone="primary"
          onConfirm={() => job.start(courseId)}
          trigger={
            <Button disabled={!ready || !props.hasTranscript || !!job.current}>
              <Sparkles aria-hidden />
              {data?.analysis ? "Analyser à nouveau" : "Analyser avec Claude"}
            </Button>
          }
        />
      )}
      {!props.hasTranscript && (
        <p className="text-muted-foreground text-sm">Transcrivez d'abord la vidéo.</p>
      )}
      {error ? (
        <ErrorState error={error} onRetry={reload} />
      ) : (
        !running && (
          <>
            <LastJob job={data?.lastJob ?? null} />
            {data?.analysis && (
              <>
                {data.analysis.rejected > 0 && (
                  <p className="text-warning text-sm">
                    {data.analysis.rejected} proposition(s) hors de la vidéo ont été écartées.
                  </p>
                )}
                <Results proposal={data.analysis.proposal} onSeek={props.onSeek} />
              </>
            )}
          </>
        )
      )}
    </Card>
  );
}
