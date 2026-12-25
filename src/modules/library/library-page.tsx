import { useEffect, useState } from "react";
import { Library as LibraryIcon, Plus, Search, Upload } from "lucide-react";
import { toast } from "sonner";
import { EmptyState, ErrorState, LoadingState } from "@/components/feedback/states";
import { Page } from "@/components/layout/page";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { formatBytes } from "@/services/format";
import * as ipc from "@/services/ipc";
import { useAsync } from "@/services/use-async";
import type { AppError, CourseStatus } from "@/types/app";
import { CourseCard } from "./course-card";
import { CourseFormDialog } from "./course-dialogs";
import type { JobControls } from "@/services/use-job";

const FILTERS: { value: CourseStatus | "all"; label: string }[] = [
  { value: "all", label: "Tous" },
  { value: "ready", label: "Prêts" },
  { value: "draft", label: "Brouillons" },
  { value: "missing", label: "Introuvables" },
];

/** Recherche sans tenir compte des accents ni des majuscules. */
const normalize = (text: string) =>
  text
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLowerCase();

export function LibraryPage({ compose }: { compose: JobControls<[]> }) {
  const { data, error, reload } = useAsync(ipc.listLibrary);
  // La liste est relue quand une composition commence ou se termine.
  const composingId = compose.current?.courseId;
  useEffect(reload, [reload, composingId]);
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<CourseStatus | "all">("all");

  /** Exécute une action puis relit le disque ; une erreur est toujours signalée. */
  function run(action: Promise<unknown>, success?: string) {
    action
      .then(() => success && toast.success(success))
      .catch((reason: AppError) =>
        toast.error("Action impossible", { description: reason.message }),
      )
      .finally(reload);
  }

  const newCourse = (
    <CourseFormDialog
      heading="Nouveau cours"
      submitLabel="Créer"
      onSubmit={(title, description) => ipc.createCourse(title, description).then(reload)}
      trigger={
        <Button>
          <Plus aria-hidden />
          Nouveau cours
        </Button>
      }
    />
  );

  const visible = data?.courses.filter(
    (course) =>
      (filter === "all" || course.status === filter) &&
      normalize(`${course.title} ${course.description}`).includes(normalize(query.trim())),
  );

  return (
    <Page title="Mes cours" description="Retrouvez et gérez vos enregistrements.">
      <div className="flex gap-3">
        <div className="relative flex-1">
          <Search aria-hidden className="text-muted-foreground absolute top-3.5 left-3 size-4" />
          <Input
            type="search"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            aria-label="Rechercher un cours"
            placeholder="Rechercher un cours"
            className="pl-10"
          />
        </div>
        <Button variant="secondary" disabled={!!composingId} onClick={() => run(ipc.importVideo())}>
          <Upload aria-hidden />
          Importer une vidéo
        </Button>
        {newCourse}
      </div>

      <div className="flex gap-2" role="group" aria-label="Filtrer par statut">
        {FILTERS.map(({ value, label }) => (
          <Button
            key={value}
            size="sm"
            variant={filter === value ? "default" : "secondary"}
            aria-pressed={filter === value}
            onClick={() => setFilter(value)}
          >
            {label}
          </Button>
        ))}
      </div>

      {error ? (
        <ErrorState error={error} onRetry={reload} />
      ) : !data || !visible ? (
        <LoadingState label="Chargement de la bibliothèque" />
      ) : data.courses.length === 0 ? (
        <EmptyState
          icon={LibraryIcon}
          title="Aucun cours"
          description="Créez votre premier cours pour commencer."
        />
      ) : visible.length === 0 ? (
        <EmptyState
          icon={Search}
          title="Aucun résultat"
          description="Modifiez la recherche ou le filtre."
        />
      ) : (
        <div className="grid grid-cols-2 gap-6 xl:grid-cols-3">
          {visible.map((course) => (
            <CourseCard
              key={course.id}
              course={course}
              progress={composingId === course.id ? compose.current?.progress : undefined}
              onCompose={composingId ? undefined : () => compose.start(course.id)}
              onRename={(title, description) =>
                ipc.updateCourse(course.id, title, description).then(reload)
              }
              onOpenFolder={() => run(ipc.openCourseFolder(course.id))}
              onDelete={() => run(ipc.deleteCourse(course.id), "Cours placé dans la Corbeille")}
            />
          ))}
        </div>
      )}

      {!!data?.orphans.length && (
        <section className="bg-card space-y-3 rounded-2xl border p-5">
          <h2 className="text-xl font-medium">Dossiers orphelins</h2>
          <p className="text-muted-foreground text-sm">
            Ces dossiers existent sur le disque mais ne figurent pas dans la bibliothèque.
          </p>
          <ul className="divide-y">
            {data.orphans.map((orphan) => (
              <li key={orphan.id} className="flex items-center justify-between gap-4 py-2 text-sm">
                <span className="truncate">
                  {orphan.id} · {formatBytes(orphan.sizeBytes)}
                </span>
                <Button
                  variant="secondary"
                  onClick={() => run(ipc.restoreCourse(orphan.id), "Cours restauré")}
                >
                  Restaurer
                </Button>
              </li>
            ))}
          </ul>
        </section>
      )}
    </Page>
  );
}
