import { CircleAlert, RotateCcw, type LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import type { AppError } from "@/types/app";

export function EmptyState(props: {
  icon: LucideIcon;
  title: string;
  description: string;
  action?: ReactNode;
}) {
  const Icon = props.icon;
  return (
    <div className="flex flex-col items-center gap-3 rounded-2xl border border-dashed px-6 py-10 text-center">
      <Icon aria-hidden className="text-copper size-9" />
      <h3 className="text-base font-medium">{props.title}</h3>
      <p className="text-muted-foreground max-w-md text-sm">{props.description}</p>
      {props.action}
    </div>
  );
}

export function LoadingState({ label }: { label: string }) {
  return (
    <div role="status" className="space-y-3">
      <span className="sr-only">{label}</span>
      <Skeleton className="h-14 w-full" />
      <Skeleton className="h-14 w-full" />
    </div>
  );
}

export function ErrorState({ error, onRetry }: { error: AppError; onRetry: () => void }) {
  return (
    <div role="alert" className="border-destructive/60 bg-card space-y-3 rounded-2xl border p-5">
      <p className="flex items-center gap-2 text-sm font-medium">
        <CircleAlert aria-hidden className="text-destructive size-4" />
        Impossible de charger ces informations
      </p>
      <p className="text-muted-foreground text-sm break-words">{error.message}</p>
      <Button variant="secondary" onClick={onRetry}>
        <RotateCcw aria-hidden />
        Réessayer
      </Button>
    </div>
  );
}
