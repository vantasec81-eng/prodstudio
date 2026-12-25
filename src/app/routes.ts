import {
  Clapperboard,
  House,
  Library,
  Scissors,
  Settings,
  Video,
  type LucideIcon,
} from "lucide-react";

export type RouteId = "home" | "recording" | "library" | "post-production" | "editing" | "settings";

export const ROUTES: { id: RouteId; label: string; icon: LucideIcon }[] = [
  { id: "home", label: "Accueil", icon: House },
  { id: "recording", label: "Enregistrement", icon: Video },
  { id: "library", label: "Mes cours", icon: Library },
  { id: "post-production", label: "Post-production", icon: Clapperboard },
  { id: "editing", label: "Montage", icon: Scissors },
  { id: "settings", label: "Paramètres", icon: Settings },
];
