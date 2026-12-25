import { useCallback, useEffect, useState } from "react";
import { Scissors, Sparkles } from "lucide-react";
import { ConfirmDialog } from "@/components/feedback/confirm-dialog";
import { ProgressBar } from "@/components/feedback/progress-bar";
import { Button } from "@/components/ui/button";
import type { JobControls } from "@/services/use-job";
import { EmptyState, ErrorState, LoadingState } from "@/components/feedback/states";
import { getEdit, getTimeline, getTranscript, listLibrary } from "@/services/ipc";
import { useAsync } from "@/services/use-async";
import type { Course } from "@/types/app";
import type { Assistant } from "./assistant-panel";
import { Editor, type RenderJob } from "./editor";
import type { TransitionsJob } from "./transition-list";
import type { VisualsJob } from "./visual-list";

interface Jobs {
  job: RenderJob;
  ask: Assistant["ask"];
  transcription: Assistant["transcription"];
  visualsJob: VisualsJob;
  transitionsJob: TransitionsJob;
  autoJob: JobControls<[dynamic: boolean]>;
}

function Workspace(props: { course: Course } & Jobs) {
  const { course, job, ask, transcription, visualsJob, transitionsJob, autoJob } = props;
  const loadEdit = useCallback(() => getEdit(course.id), [course.id]);
  const loadTimeline = useCallback(() => getTimeline(course.id), [course.id]);
  const loadText = useCallback(() => getTranscript(course.id), [course.id]);
  const edit = useAsync(loadEdit);
  const timeline = useAsync(loadTimeline);
  const text = useAsync(loadText);
  const running = job.current?.courseId === course.id;
  const { reload } = edit;
  const asking = ask.current?.courseId === course.id;
  const transcribing = transcription.current?.courseId === course.id;
  const reloadText = text.reload;
  const illustrating = visualsJob.current?.courseId === course.id;
  // Affiche la nouvelle vidéo ou les nouvelles propositions dès qu'un traitement se termine.
  const linking = transitionsJob.current?.courseId === course.id;
  const automating = autoJob.current?.courseId === course.id;
  useEffect(() => {
    if (!running && !asking && !illustrating && !linking && !automating) reload();
  }, [running, asking, illustrating, linking, automating, reload]);
  useEffect(() => {
    if (!transcribing && !automating) reloadText();
  }, [transcribing, automating, reloadText]);

  if (edit.error) return <ErrorState error={edit.error} onRetry={reload} />;
  if (!edit.data) return <LoadingState label="Chargement du montage" />;
  return (
    <>
      <div className="flex items-center gap-3">
        {automating ? (
          <div role="status" className="w-72">
            <ProgressBar label="Transcription puis Claude" value={autoJob.current!.progress} />
          </div>
        ) : (
          <ConfirmDialog
            title="Lancer le montage automatique ?"
            description="La vidéo est transcrite sur ce Mac, puis le texte et les instants des silences sont envoyés à Claude (jamais la vidéo). Il propose coupes, titres, visuels et transitions ; vous validez avant l'export. Cela consomme votre quota."
            confirmLabel="Lancer"
            tone="primary"
            onConfirm={() => autoJob.start(course.id, false)}
            trigger={
              <Button disabled={!!autoJob.current}>
                <Sparkles aria-hidden />
                Montage automatique
              </Button>
            }
          />
        )}
        <p className="text-muted-foreground text-xs">
          Ensuite : « Tout accepter », puis « Exporter la vidéo ».
        </p>
      </div>
      {timeline.error && (
        <p role="alert" className="text-warning text-sm">
          Images et son de la ligne de temps indisponibles : {timeline.error.message}
        </p>
      )}
      <Editor
        courseId={course.id}
        videoPath={course.videoPath!}
        view={edit.data}
        timeline={timeline.data}
        lines={text.data?.transcript?.segments ?? []}
        job={job}
        visualsJob={visualsJob}
        transitionsJob={transitionsJob}
        autoJob={autoJob}
        assistant={{
          ask,
          transcription,
          model: text.data?.models.at(-1) ?? "",
          hasText: !!text.data?.transcript?.segments.length,
        }}
      />
    </>
  );
}

export function EditingPage(props: Jobs) {
  const { job } = props;
  const { data, error, reload } = useAsync(listLibrary);
  const [selected, setSelected] = useState("");
  const courses = data?.courses.filter((course) => course.videoPath) ?? [];
  const course = courses.find((c) => c.id === (selected || job.current?.courseId)) ?? courses[0];

  return (
    <div className="flex h-full min-h-[600px] flex-col gap-3 p-4">
      <header className="flex items-center gap-4">
        <h1 className="text-xl font-semibold">Montage</h1>
        {course && (
          <select
            aria-label="Cours"
            value={course.id}
            onChange={(e) => setSelected(e.target.value)}
            className="border-input bg-card h-9 w-72 rounded-md border px-3 text-sm"
          >
            {courses.map((c) => (
              <option key={c.id} value={c.id}>
                {c.title}
              </option>
            ))}
          </select>
        )}
      </header>
      {error ? (
        <ErrorState error={error} onRetry={reload} />
      ) : !data ? (
        <LoadingState label="Chargement des cours" />
      ) : !course ? (
        <EmptyState
          icon={Scissors}
          title="Aucune vidéo à monter"
          description="Enregistrez un cours : il apparaîtra ici une fois le MP4 créé."
        />
      ) : (
        <Workspace key={course.id} course={course} {...props} />
      )}
    </div>
  );
}
