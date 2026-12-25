import { Clapperboard, HardDrive, Video } from "lucide-react";
import type { RouteId } from "@/app/routes";
import { EmptyState, ErrorState, LoadingState } from "@/components/feedback/states";
import { StatusBadge } from "@/components/feedback/status-badge";
import { Card, Page } from "@/components/layout/page";
import { claudeLabel, formatBytes, formatDate } from "@/services/format";
import { listLibrary } from "@/services/ipc";
import { useAsync } from "@/services/use-async";
import type { AppStatus, ClaudeStatus } from "@/types/app";

export function DashboardPage(props: {
  status?: AppStatus;
  claude?: ClaudeStatus;
  onNavigate: (id: RouteId) => void;
}) {
  const courses = useAsync(listLibrary);

  return (
    <Page title="Bienvenue" description="Préparez, enregistrez et finalisez vos formations.">
      <button
        type="button"
        onClick={() => props.onNavigate("recording")}
        className="bg-ember focus-visible:ring-ring flex w-full items-center gap-5 rounded-2xl p-8 text-left outline-none transition hover:brightness-110 focus-visible:ring-3 active:brightness-95"
      >
        <Video aria-hidden className="size-10 shrink-0" />
        <span>
          <span className="block text-2xl font-semibold">Nouvel enregistrement</span>
          <span className="text-sm">Écran, webcam et microphone</span>
        </span>
      </button>

      <Card title="Derniers cours">
        {courses.error ? (
          <ErrorState error={courses.error} onRetry={courses.reload} />
        ) : !courses.data ? (
          <LoadingState label="Chargement des cours" />
        ) : courses.data.courses.length === 0 ? (
          <EmptyState
            icon={Video}
            title="Aucun cours enregistré"
            description="Vos enregistrements apparaîtront ici."
          />
        ) : (
          <ul className="divide-y">
            {courses.data.courses.slice(0, 5).map((course) => (
              <li key={course.id} className="flex items-center justify-between gap-4 py-3">
                <span className="truncate text-sm">{course.title}</span>
                <span className="text-muted-foreground flex shrink-0 items-center gap-3 text-xs">
                  {formatDate(course.createdAt)}
                  <StatusBadge status={course.status} />
                </span>
              </li>
            ))}
          </ul>
        )}
      </Card>

      <div className="grid grid-cols-2 gap-6">
        <Card title="Stockage">
          <p className="flex items-center gap-3 text-sm">
            <HardDrive aria-hidden className="text-copper size-5" />
            {props.status ? `${formatBytes(props.status.freeBytes)} disponibles` : "Lecture…"}
          </p>
        </Card>
        <Card title="Claude Code">
          <p className="text-muted-foreground flex items-center gap-3 text-sm">
            <Clapperboard aria-hidden className="text-copper size-5 shrink-0" />
            {claudeLabel(props.claude)}
          </p>
        </Card>
      </div>
    </Page>
  );
}
