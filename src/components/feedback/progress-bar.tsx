export function ProgressBar({ label, value }: { label: string; value: number }) {
  const percent = Math.round(value * 100);
  return (
    <div className="text-muted-foreground space-y-1 text-xs">
      <p>
        {label} : {percent} %
      </p>
      <div
        role="progressbar"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={percent}
        className="bg-secondary h-2 overflow-hidden rounded-full"
      >
        <div className="bg-primary h-full" style={{ width: `${percent}%` }} />
      </div>
    </div>
  );
}
