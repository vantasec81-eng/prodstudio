import { convertFileSrc } from "@tauri-apps/api/core";
import { Clapperboard, FolderOpen, Pencil, Play, Trash2, Video } from "lucide-react";
import { ConfirmDialog } from "@/components/feedback/confirm-dialog";
import { ProgressBar } from "@/components/feedback/progress-bar";
import { StatusBadge } from "@/components/feedback/status-badge";
import { Button } from "@/components/ui/button";
import { formatBytes, formatDate, formatDuration } from "@/services/format";
import type { Course } from "@/types/app";
import { CourseFormDialog, PlayerDialog } from "./course-dialogs";

export function CourseCard(props: {
  course: Course;
  /** Avancement de la composition de ce cours, de 0 à 1. */
  progress?: number;
  /** Absent tant qu'une composition est en cours. */
  onCompose?: () => void;
  onRename: (title: string, description: string) => Promise<unknown>;
  onOpenFolder: () => void;
  onDelete: () => void;
}) {
  const { course } = props;
  return (
    <article className="bg-card hover:border-copper overflow-hidden rounded-2xl border transition-colors">
      <div className="bg-background flex aspect-video items-center justify-center">
        {course.thumbnailPath ? (
          <img
            src={convertFileSrc(course.thumbnailPath)}
            alt=""
            className="size-full object-cover"
          />
        ) : (
          <Video aria-hidden className="text-muted-foreground size-8" />
        )}
      </div>
      <div className="space-y-3 p-4">
        <h2 className="truncate text-base font-medium" title={course.title}>
          {course.title}
        </h2>
        <p className="text-muted-foreground text-xs">
          {[
            formatDate(course.createdAt),
            course.durationMs === null ? "Durée —" : formatDuration(course.durationMs),
            formatBytes(course.sizeBytes),
          ].join(" · ")}
        </p>
        <StatusBadge status={course.status} />
        {props.progress !== undefined && <ProgressBar label="Composition" value={props.progress} />}
        <div className="flex gap-2">
          {course.videoPath ? (
            <PlayerDialog
              title={course.title}
              path={course.videoPath}
              trigger={
                <Button>
                  <Play aria-hidden />
                  Lire
                </Button>
              }
            />
          ) : course.hasSources ? (
            <Button disabled={!props.onCompose} onClick={props.onCompose}>
              <Clapperboard aria-hidden />
              Créer le MP4
            </Button>
          ) : (
            <Button disabled>
              <Play aria-hidden />
              Lire
            </Button>
          )}
          <CourseFormDialog
            heading="Modifier le cours"
            submitLabel="Enregistrer"
            course={course}
            onSubmit={props.onRename}
            trigger={
              <Button variant="secondary" size="icon-lg" aria-label="Renommer" title="Renommer">
                <Pencil aria-hidden />
              </Button>
            }
          />
          <Button
            variant="secondary"
            size="icon-lg"
            aria-label="Ouvrir le dossier"
            title="Ouvrir le dossier"
            disabled={course.status === "missing"}
            onClick={props.onOpenFolder}
          >
            <FolderOpen aria-hidden />
          </Button>
          <ConfirmDialog
            title={`Supprimer « ${course.title} » ?`}
            description="Le cours est retiré de la bibliothèque et ses fichiers sont placés dans la Corbeille du Mac."
            confirmLabel="Supprimer"
            onConfirm={props.onDelete}
            trigger={
              <Button variant="destructive" size="icon-lg" aria-label="Supprimer" title="Supprimer">
                <Trash2 aria-hidden />
              </Button>
            }
          />
        </div>
      </div>
    </article>
  );
}
