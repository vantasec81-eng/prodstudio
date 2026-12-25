import { useCallback, useEffect, useRef, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { Clapperboard, FileText, Scissors } from "lucide-react";
import { ConfirmDialog } from "@/components/feedback/confirm-dialog";
import { ProgressBar } from "@/components/feedback/progress-bar";
import { EmptyState, ErrorState, LoadingState } from "@/components/feedback/states";
import { Page } from "@/components/layout/page";
import { Button } from "@/components/ui/button";
import { getTranscript, listLibrary } from "@/services/ipc";
import { useAsync } from "@/services/use-async";
import type { JobControls } from "@/services/use-job";
import type { Course } from "@/types/app";
import { AnalysisPanel } from "./analysis-panel";
import { TranscriptEditor } from "./transcript-editor";

type Job = JobControls<[model: string]>;
interface Jobs {
  job: Job;
  analysis: JobControls<[]>;
  onEdit: () => void;
}

function Workspace({ course, job, analysis, onEdit }: { course: Course } & Jobs) {
  const load = useCallback(() => getTranscript(course.id), [course.id]);
  const { data, error, reload } = useAsync(load);
  const [chosen, setChosen] = useState("");
  const video = useRef<HTMLVideoElement>(null);
  const running = job.current?.courseId === course.id;
  // Relit le fichier quand une transcription se termine.
  useEffect(() => {
    if (!running) reload();
  }, [running, reload]);

  if (error) return <ErrorState error={error} onRetry={reload} />;
  if (!data) return <LoadingState label="Chargement de la transcription" />;

  const model = data.models.includes(chosen) ? chosen : (data.models.at(-1) ?? "");
  const { transcript } = data;
  const start = () => job.start(course.id, model);
  function seek(seconds: number) {
    const player = video.current;
    if (!player) return;
    player.currentTime = seconds;
    void player.play();
  }

  return (
    <div className="space-y-6">
      <div className="grid grid-cols-2 items-start gap-6">
        <div className="space-y-3">
          <video
            ref={video}
            src={convertFileSrc(course.videoPath!)}
            controls
            className="bg-card aspect-video w-full rounded-2xl border"
          />
          {data.models.length === 0 ? (
            <p role="alert" className="text-warning text-sm break-words">
              Aucun modèle Whisper. Placez un fichier ggml-….bin dans {data.modelsDir}
            </p>
          ) : (
            <label className="block space-y-1 text-sm">
              <span>Modèle de transcription</span>
              <select
                value={model}
                onChange={(e) => setChosen(e.target.value)}
                className="border-input bg-card h-11 w-full rounded-md border px-3"
              >
                {data.models.map((name) => (
                  <option key={name} value={name}>
                    {name.replace(/^ggml-|\.bin$/g, "")}
                  </option>
                ))}
              </select>
            </label>
          )}
          {running ? (
            <ProgressBar label="Transcription" value={job.current!.progress} />
          ) : transcript ? (
            <ConfirmDialog
              title="Transcrire à nouveau ?"
              description="Le texte actuel, avec vos corrections, sera remplacé. Une copie est gardée dans le dossier du projet."
              confirmLabel="Remplacer"
              onConfirm={start}
              trigger={
                <Button variant="secondary" disabled={!model || !!job.current}>
                  Transcrire à nouveau
                </Button>
              }
            />
          ) : (
            <Button disabled={!model || !!job.current} onClick={start}>
              <FileText aria-hidden />
              Transcrire
            </Button>
          )}
          <p className="text-muted-foreground text-xs">
            Transcription en français, sur ce Mac uniquement.
          </p>
        </div>

        {running ? (
          <LoadingState label="Transcription en cours" />
        ) : !transcript ? (
          <EmptyState
            icon={FileText}
            title="Pas encore de transcription"
            description="Lancez la transcription pour obtenir le texte horodaté."
          />
        ) : transcript.segments.length === 0 ? (
          <EmptyState
            icon={FileText}
            title="Aucune parole détectée"
            description="Vérifiez le son de la vidéo."
          />
        ) : (
          <div className="space-y-2">
            {transcript.source !== course.videoPath?.split("/").at(-1) && (
              <p role="alert" className="text-warning text-sm">
                La vidéo a changé depuis cette transcription.
              </p>
            )}
            <TranscriptEditor courseId={course.id} lines={transcript.segments} onSeek={seek} />
          </div>
        )}
      </div>
      <AnalysisPanel
        courseId={course.id}
        hasTranscript={!!transcript?.segments.length && !running}
        job={analysis}
        onSeek={seek}
      />
      <Button onClick={onEdit}>
        <Scissors aria-hidden />
        Ouvrir le montage
      </Button>
    </div>
  );
}

export function PostProductionPage({ job, analysis, onEdit }: Jobs) {
  const { data, error, reload } = useAsync(listLibrary);
  const [selected, setSelected] = useState("");
  const courses = data?.courses.filter((course) => course.videoPath) ?? [];
  const course = courses.find((c) => c.id === (selected || job.current?.courseId)) ?? courses[0];

  return (
    <Page title="Post-production" description="Transcrivez et corrigez le texte de vos cours.">
      {error ? (
        <ErrorState error={error} onRetry={reload} />
      ) : !data ? (
        <LoadingState label="Chargement des cours" />
      ) : !course ? (
        <EmptyState
          icon={Clapperboard}
          title="Aucune vidéo à traiter"
          description="Enregistrez un cours : il apparaîtra ici une fois le MP4 créé."
        />
      ) : (
        <>
          <label className="block max-w-md space-y-1 text-sm">
            <span>Cours</span>
            <select
              value={course.id}
              onChange={(e) => setSelected(e.target.value)}
              className="border-input bg-card h-11 w-full rounded-md border px-3"
            >
              {courses.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.title}
                </option>
              ))}
            </select>
          </label>
          <Workspace
            key={course.id}
            course={course}
            job={job}
            analysis={analysis}
            onEdit={onEdit}
          />
        </>
      )}
    </Page>
  );
}
