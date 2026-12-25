import { useEffect, useRef, type PointerEvent as ReactPointerEvent } from "react";
import { cn } from "cn";
import { formatDuration } from "@/services/format";
import type { Cut, Title, Transition, Visual } from "@/types/app";

export interface Range {
  start: number;
  end: number;
}

interface Props {
  duration: number;
  time: number;
  zoom: number;
  peaks: number[];
  filmstrip: string | null;
  cuts: Cut[];
  titles: Title[];
  visuals: Visual[];
  transitions: Transition[];
  selection: Range | null;
  selectedCut: string | null;
  onSeek: (seconds: number) => void;
  onSelect: (range: Range | null) => void;
  onSelectCut: (id: string) => void;
  onResize: (id: string, range: Range) => void;
}

const TICKS = [1, 2, 5, 10, 30, 60, 300, 600, 1800];

export function Timeline(props: Props) {
  const { duration, zoom } = props;
  const scroller = useRef<HTMLDivElement>(null);
  const track = useRef<HTMLDivElement>(null);
  const percent = (seconds: number) => `${(seconds / duration) * 100}%`;
  const step = TICKS.find((s) => duration / s <= 10 * zoom) ?? 3600;

  // La tête de lecture reste visible quand la ligne de temps est agrandie.
  useEffect(() => {
    const box = scroller.current;
    if (!box) return;
    const x = (props.time / duration) * box.scrollWidth;
    if (x < box.scrollLeft || x > box.scrollLeft + box.clientWidth - 24) {
      box.scrollLeft = x - box.clientWidth / 4;
    }
  }, [props.time, duration, zoom]);

  function at(clientX: number) {
    const box = track.current!.getBoundingClientRect();
    return Math.max(0, Math.min(duration, ((clientX - box.left) / box.width) * duration));
  }

  /** Suit la souris jusqu'au relâchement, même hors de la piste. */
  function drag(move: (seconds: number) => void, up?: () => void) {
    const onMove = (event: PointerEvent) => move(at(event.clientX));
    const onUp = () => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
      up?.();
    };
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
  }

  function startSelection(event: ReactPointerEvent) {
    event.preventDefault();
    const from = at(event.clientX);
    props.onSelect(null);
    props.onSeek(from);
    drag((to) => {
      props.onSeek(to);
      if (Math.abs(to - from) >= 0.1) {
        props.onSelect({ start: Math.min(from, to), end: Math.max(from, to) });
      }
    });
  }

  function startResize(event: ReactPointerEvent, cut: Cut, edge: "start" | "end") {
    event.preventDefault();
    event.stopPropagation();
    let range = { start: cut.start, end: cut.end };
    props.onSelectCut(cut.id);
    drag(
      (to) => {
        range =
          edge === "start"
            ? { start: Math.min(to, cut.end - 0.1), end: cut.end }
            : { start: cut.start, end: Math.max(to, cut.start + 0.1) };
        props.onSeek(range[edge]);
        // Aperçu direct du bord déplacé ; enregistré au relâchement.
        const block = track.current?.querySelector<HTMLElement>(`[data-cut="${cut.id}"]`);
        if (block) {
          block.style.left = percent(range.start);
          block.style.width = percent(range.end - range.start);
        }
      },
      () => props.onResize(cut.id, range),
    );
  }

  const wave = props.peaks
    .map((p, i) => `M${i + 0.5} ${50 - Math.max(1, p * 48)}V${50 + Math.max(1, p * 48)}`)
    .join("");

  return (
    <div ref={scroller} className="bg-background overflow-x-auto rounded-md border">
      <div
        ref={track}
        onPointerDown={startSelection}
        role="slider"
        aria-label="Ligne de temps"
        aria-valuemin={0}
        aria-valuemax={Math.round(duration)}
        aria-valuenow={Math.round(props.time)}
        aria-valuetext={formatDuration(props.time * 1000)}
        tabIndex={0}
        className="relative cursor-text touch-none select-none"
        style={{ width: `${zoom * 100}%` }}
      >
        <div className="text-muted-foreground relative h-5 border-b text-[11px]">
          {Array.from({ length: Math.floor(duration / step) + 1 }, (_, i) => (
            <span
              key={i}
              className="border-border absolute top-0 h-full border-l pl-1 whitespace-nowrap tabular-nums"
              style={{ left: percent(i * step) }}
            >
              {formatDuration(i * step * 1000)}
            </span>
          ))}
        </div>
        <div
          className="h-14"
          style={
            props.filmstrip
              ? { backgroundImage: `url("${props.filmstrip}")`, backgroundSize: "100% 100%" }
              : undefined
          }
        />
        <svg
          aria-hidden
          viewBox={`0 0 ${Math.max(1, props.peaks.length)} 100`}
          preserveAspectRatio="none"
          className="text-muted-foreground bg-card block h-16 w-full"
        >
          <path d={wave} stroke="currentColor" strokeWidth={1} fill="none" />
        </svg>

        {props.cuts.map((cut) => (
          <div
            key={`${cut.id}-${cut.start}-${cut.end}`}
            data-cut={cut.id}
            onPointerDown={(event) => {
              event.stopPropagation();
              props.onSelectCut(cut.id);
              props.onSeek(cut.start);
            }}
            title={cut.reason || "Coupe manuelle"}
            className={cn(
              "absolute top-5 bottom-0 cursor-pointer border-y-2",
              cut.status === "accepted" && "bg-destructive/50 border-destructive",
              cut.status === "pending" && "bg-warning/30 border-warning border-dashed",
              cut.status === "rejected" && "border-muted-foreground border-dashed opacity-60",
              props.selectedCut === cut.id && "ring-foreground z-10 ring-2",
            )}
            style={{ left: percent(cut.start), width: percent(cut.end - cut.start) }}
          >
            {(["start", "end"] as const).map((edge) => (
              <span
                key={edge}
                onPointerDown={(event) => startResize(event, cut, edge)}
                className={cn(
                  "bg-foreground absolute inset-y-0 w-1.5 cursor-ew-resize",
                  edge === "start" ? "left-0 rounded-r" : "right-0 rounded-l",
                )}
              />
            ))}
          </div>
        ))}

        {props.titles
          .filter((title) => title.status !== "rejected")
          .map((title) => (
            <div
              key={title.id}
              title={title.text}
              onPointerDown={(event) => {
                event.stopPropagation();
                props.onSeek(title.start);
              }}
              className={cn(
                "bg-secondary border-primary absolute top-5 z-10 h-5 cursor-pointer truncate rounded-sm border px-1 text-[11px]",
                title.status === "pending" && "border-dashed",
              )}
              style={{
                left: percent(title.start),
                width: percent(Math.min(title.duration, duration - title.start)),
              }}
            >
              {title.text}
            </div>
          ))}

        {props.visuals
          .filter((visual) => visual.status !== "rejected")
          .map((visual) => (
            <div
              key={visual.id}
              title={visual.title}
              onPointerDown={(event) => {
                event.stopPropagation();
                props.onSeek(visual.start + 0.5);
              }}
              className={cn(
                "bg-accent border-primary absolute top-11 z-10 h-5 cursor-pointer truncate rounded-sm border px-1 text-[11px]",
                visual.status === "pending" && "border-dashed",
              )}
              style={{
                left: percent(visual.start),
                width: percent(Math.min(visual.duration, duration - visual.start)),
              }}
            >
              {visual.title}
            </div>
          ))}

        {props.transitions
          .filter((t) => t.status !== "rejected")
          .map((t) => (
            <span
              key={t.id}
              title={`Transition à ${t.start.toFixed(1)} s`}
              onPointerDown={(event) => {
                event.stopPropagation();
                props.onSeek(t.start);
              }}
              className={cn(
                "border-foreground absolute bottom-1 z-10 size-3 -translate-x-1/2 rotate-45 cursor-pointer border",
                t.status === "accepted" ? "bg-primary" : "bg-card border-dashed",
              )}
              style={{ left: percent(t.start) }}
            />
          ))}

        {props.selection && (
          <div
            className="bg-primary/30 border-primary pointer-events-none absolute top-5 bottom-0 border-x-2"
            style={{
              left: percent(props.selection.start),
              width: percent(props.selection.end - props.selection.start),
            }}
          />
        )}
        <div
          className="bg-primary pointer-events-none absolute inset-y-0 z-20 w-0.5"
          style={{ left: percent(props.time) }}
        />
      </div>
    </div>
  );
}
