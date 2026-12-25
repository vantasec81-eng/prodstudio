/** Unités en base 1000, comme le Finder. */
export function formatBytes(bytes: number): string {
  const [value, unit] =
    bytes >= 1e9 ? [bytes / 1e9, "Go"] : bytes >= 1e6 ? [bytes / 1e6, "Mo"] : [bytes / 1e3, "Ko"];
  return `${value.toLocaleString("fr-FR", { maximumFractionDigits: value < 10 ? 1 : 0 })} ${unit}`;
}

export function formatDuration(ms: number): string {
  const total = Math.round(ms / 1000);
  const [h, m, s] = [Math.floor(total / 3600), Math.floor(total / 60) % 60, total % 60];
  const two = (n: number) => String(n).padStart(2, "0");
  return h ? `${h}:${two(m)}:${two(s)}` : `${m}:${two(s)}`;
}

/** Les dates SQLite sont en UTC, au format "AAAA-MM-JJ HH:MM:SS". */
export function formatDate(sqliteDate: string): string {
  return new Date(`${sqliteDate.replace(" ", "T")}Z`).toLocaleDateString("fr-FR", {
    dateStyle: "medium",
  });
}

export function claudeLabel(status?: {
  installed: boolean;
  subscription: boolean;
  plan: string | null;
}): string {
  if (!status) return "Claude : vérification…";
  if (!status.installed) return "Claude : absent";
  return status.subscription ? `Claude : connecté (${status.plan})` : "Claude : déconnecté";
}
