import { CircleAlert, CircleCheck, CircleDashed, LoaderCircle } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import type { CourseStatus } from "@/types/app";

/** Icône et libellé : la couleur ne porte jamais seule l'information. */
const STATUS = {
  draft: { label: "Brouillon", icon: CircleDashed, color: "text-muted-foreground" },
  composing: { label: "Composition", icon: LoaderCircle, color: "text-info" },
  ready: { label: "Prêt", icon: CircleCheck, color: "text-success" },
  failed: { label: "Échec", icon: CircleAlert, color: "text-destructive" },
  missing: { label: "Fichiers introuvables", icon: CircleAlert, color: "text-warning" },
} as const;

export function StatusBadge({ status }: { status: CourseStatus }) {
  const { label, icon: Icon, color } = STATUS[status] ?? STATUS.draft;
  return (
    <Badge variant="outline" className={color}>
      <Icon aria-hidden />
      {label}
    </Badge>
  );
}
