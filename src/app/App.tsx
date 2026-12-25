import { useEffect, useState } from "react";
import { toast } from "sonner";
import type { RouteId } from "@/app/routes";
import { Sidebar } from "@/components/layout/sidebar";
import { Toaster } from "@/components/ui/sonner";
import { DashboardPage } from "@/modules/dashboard/dashboard-page";
import { EditingPage } from "@/modules/editing/editing-page";
import { LibraryPage } from "@/modules/library/library-page";
import { PostProductionPage } from "@/modules/post-production/post-production-page";
import { RecordingPage } from "@/modules/recording/recording-page";
import { useCapture } from "@/modules/recording/use-capture";
import { useJob } from "@/services/use-job";
import { SettingsPage } from "@/modules/settings/settings-page";
import {
  analyzeCourse,
  askAssistant,
  autoEdit,
  proposeVisuals,
  proposeTransitions,
  claudeStatus,
  composeCourse,
  getAppStatus,
  renderEdit,
  transcribeCourse,
} from "@/services/ipc";
import { useAsync } from "@/services/use-async";

/** En dessous de cette largeur, la navigation se réduit d'elle-même. */
const NARROW = "(max-width: 1200px)";

const COMPOSE = { done: "Vidéo prête dans « Mes cours »", failed: "Composition impossible" };
const TRANSCRIBE = { done: "Transcription prête", failed: "Transcription impossible" };
const ANALYZE = { done: "Propositions de Claude prêtes", failed: "Analyse interrompue" };
const RENDER = { done: "Vidéo exportée", failed: "Export impossible" };
const ASSIST = { done: "Claude a répondu", failed: "Demande à Claude impossible" };
const TRANSITIONS = {
  done: "Transitions proposées",
  failed: "Proposition de transitions impossible",
};
const AUTO = {
  done: "Montage prêt : vérifiez puis validez",
  failed: "Montage automatique impossible",
};
const VISUALS = { done: "Visuels proposés", failed: "Proposition de visuels impossible" };

export function App() {
  const [route, setRoute] = useState<RouteId>("home");
  const [collapsed, setCollapsed] = useState(() => window.matchMedia(NARROW).matches);
  const { data: status, error } = useAsync(getAppStatus);
  const { data: claude } = useAsync(claudeStatus);
  const compose = useJob("compose", composeCourse, COMPOSE);
  const transcription = useJob("transcribe", transcribeCourse, TRANSCRIBE);
  const analysis = useJob("analyze", analyzeCourse, ANALYZE);
  const render = useJob("render", renderEdit, RENDER);
  const assistant = useJob("assist", askAssistant, ASSIST);
  const visuals = useJob("visuals", proposeVisuals, VISUALS);
  const auto = useJob("auto", autoEdit, AUTO);
  const transitions = useJob("transitions", proposeTransitions, TRANSITIONS);
  const capture = useCapture(compose.start);
  const recording = capture.state.phase === "recording" || capture.state.phase === "paused";

  /** Quitter la page Enregistrement coupe la caméra et le micro de l'aperçu. */
  function navigate(id: RouteId) {
    if (id !== "recording" && capture.state.previewOnly) void capture.stop();
    setRoute(id);
  }

  useEffect(() => {
    const query = window.matchMedia(NARROW);
    const update = () => setCollapsed(query.matches);
    query.addEventListener("change", update);
    return () => query.removeEventListener("change", update);
  }, []);

  useEffect(() => {
    if (error) toast.error("État de l'application indisponible", { description: error.message });
  }, [error]);

  const pages: Record<RouteId, React.ReactNode> = {
    home: <DashboardPage status={status} claude={claude} onNavigate={navigate} />,
    recording: <RecordingPage capture={capture} />,
    library: <LibraryPage compose={compose} />,
    "post-production": (
      <PostProductionPage
        job={transcription}
        analysis={analysis}
        onEdit={() => navigate("editing")}
      />
    ),
    editing: (
      <EditingPage
        job={render}
        ask={assistant}
        transcription={transcription}
        visualsJob={visuals}
        transitionsJob={transitions}
        autoJob={auto}
      />
    ),
    settings: <SettingsPage />,
  };

  return (
    <div className="flex h-screen overflow-hidden">
      <Sidebar
        current={route}
        collapsed={collapsed}
        status={status}
        claude={claude}
        onNavigate={navigate}
        onToggle={() => setCollapsed((value) => !value)}
      />
      <main className="min-w-0 flex-1 overflow-y-auto">
        {recording && route !== "recording" && (
          <button
            type="button"
            onClick={() => setRoute("recording")}
            className="bg-accent sticky top-0 z-10 w-full border-b p-3 text-sm"
          >
            {capture.state.phase === "paused"
              ? "Enregistrement en pause"
              : "Enregistrement en cours"}{" "}
            — revenir aux commandes
          </button>
        )}
        {pages[route]}
      </main>
      <Toaster />
    </div>
  );
}
