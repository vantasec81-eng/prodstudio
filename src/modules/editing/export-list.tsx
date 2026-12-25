import { convertFileSrc } from "@tauri-apps/api/core";
import { Download, FolderOpen } from "lucide-react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { formatBytes } from "@/services/format";
import { copyExport, revealExport } from "@/services/ipc";
import type { AppError, ExportFile } from "@/types/app";

const when = (utc: string) =>
  new Date(`${utc.replace(" ", "T")}Z`).toLocaleString("fr-FR", {
    dateStyle: "medium",
    timeStyle: "short",
  });

const failed = (reason: AppError) =>
  toast.error("Action impossible", { description: reason.message });

/** Historique des exports, le plus récent d'abord. */
export function ExportList({ courseId, files }: { courseId: string; files: ExportFile[] }) {
  if (files.length === 0) {
    return <p className="text-muted-foreground text-sm">Aucune vidéo exportée pour l'instant.</p>;
  }
  return (
    <div className="space-y-3 text-sm">
      <video
        key={files[0].path}
        src={convertFileSrc(files[0].path)}
        controls
        preload="metadata"
        className="bg-background aspect-video w-full rounded-md border"
      />
      <ul className="space-y-2">
        {files.map((file) => (
          <li key={file.path} className="space-y-2 rounded-md border p-3">
            <p className="font-medium break-all">{file.name}</p>
            <p className="text-muted-foreground text-xs">
              {[file.created && when(file.created), file.resolution, formatBytes(file.size)]
                .filter(Boolean)
                .join(" · ")}
            </p>
            <div className="flex flex-wrap gap-2">
              <Button
                size="sm"
                variant="secondary"
                onClick={() => revealExport(courseId, file.name).catch(failed)}
              >
                <FolderOpen aria-hidden />
                Finder
              </Button>
              <Button
                size="sm"
                variant="secondary"
                onClick={() =>
                  copyExport(courseId, file.name)
                    .then((name) => toast.success(`Copiée dans Téléchargements : ${name}`))
                    .catch(failed)
                }
              >
                <Download aria-hidden />
                Vers Téléchargements
              </Button>
            </div>
          </li>
        ))}
      </ul>
    </div>
  );
}
