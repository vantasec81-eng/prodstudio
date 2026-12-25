import logo from "@/assets/logo.svg";
import { HardDrive, PanelLeftClose, PanelLeftOpen, Sparkles } from "lucide-react";
import { ROUTES, type RouteId } from "@/app/routes";
import { Button } from "@/components/ui/button";
import { claudeLabel, formatBytes } from "@/services/format";
import type { AppStatus, ClaudeStatus } from "@/types/app";
import { cn } from "cn";

export function Sidebar(props: {
  current: RouteId;
  collapsed: boolean;
  status?: AppStatus;
  claude?: ClaudeStatus;
  onNavigate: (id: RouteId) => void;
  onToggle: () => void;
}) {
  const { collapsed, status } = props;
  const Toggle = collapsed ? PanelLeftOpen : PanelLeftClose;
  const info = [
    { icon: Sparkles, text: claudeLabel(props.claude) },
    { icon: HardDrive, text: status ? `${formatBytes(status.freeBytes)} libres` : "Disque : …" },
  ];

  return (
    <aside
      className={cn(
        "bg-background flex h-screen shrink-0 flex-col border-r p-3 transition-[width] duration-200",
        collapsed ? "w-18" : "w-60",
      )}
    >
      <div className="mb-6 flex h-11 items-center gap-3 px-3">
        <img src={logo} alt="" className="size-7 shrink-0" />
        {!collapsed && <span className="truncate text-sm font-semibold">Vanta Studio</span>}
      </div>

      <nav aria-label="Navigation principale" className="space-y-1">
        {ROUTES.map(({ id, label, icon: Icon }) => {
          const active = id === props.current;
          return (
            <button
              key={id}
              type="button"
              onClick={() => props.onNavigate(id)}
              aria-current={active ? "page" : undefined}
              title={collapsed ? label : undefined}
              className={cn(
                "focus-visible:ring-ring relative flex h-11 w-full items-center gap-3 rounded-md px-3 text-sm outline-none transition-colors focus-visible:ring-2",
                active
                  ? "bg-accent text-foreground before:bg-primary before:absolute before:inset-y-2 before:left-0 before:w-0.5 before:rounded-full"
                  : "text-muted-foreground hover:bg-card hover:text-foreground",
              )}
            >
              <Icon aria-hidden className="size-5 shrink-0" />
              <span className={collapsed ? "sr-only" : "truncate"}>{label}</span>
            </button>
          );
        })}
      </nav>

      <div className="text-muted-foreground mt-auto space-y-2 text-xs">
        {info.map(({ icon: Icon, text }) => (
          <p key={text} title={text} className="flex items-center gap-3 px-3">
            <Icon aria-hidden className="size-4 shrink-0" />
            <span className={collapsed ? "sr-only" : "truncate"}>{text}</span>
          </p>
        ))}
        {!collapsed && status && <p className="px-3">Version {status.version}</p>}
        <Button
          variant="ghost"
          size="icon"
          onClick={props.onToggle}
          aria-label={collapsed ? "Déplier la navigation" : "Réduire la navigation"}
        >
          <Toggle aria-hidden />
        </Button>
      </div>
    </aside>
  );
}
