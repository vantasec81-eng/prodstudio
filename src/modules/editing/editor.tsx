import { useEffect, useRef, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { Pause, Play, Redo2, Scissors, SkipBack, Undo2, ZoomIn, ZoomOut } from "lucide-react";
import { toast } from "sonner";
import { ProgressBar } from "@/components/feedback/progress-bar";
import { AssistantPanel, type Assistant } from "./assistant-panel";
import { drawTitle, titlePng } from "./title-image";
import { TitleList } from "./title-list";
import { TransitionList, type TransitionsJob } from "./transition-list";
import { ExportDialog } from "./export-dialog";
import { ExportList } from "./export-list";
import { captionPng, subtitlePng } from "./subtitle-image";
import { StylePanel } from "./style-panel";
import { stageSubtitle, subtitleCues } from "@/services/ipc";
import { Button } from "@/components/ui/button";
import { formatDuration } from "@/services/format";
import type { JobControls } from "@/services/use-job";
import type {
  Cut,
  EditView,
  ExportSettings,
  Montage,
  TimelineView,
  Title,
  TranscriptLine,
  Transition,
  Visual,
} from "@/types/app";
import { CutList } from "./cut-list";
import { Timeline, type Range } from "./timeline";
import { useMontage } from "./use-montage";
import { visualPng, ZONES } from "./visual-engine";
import { VisualList, type VisualsJob } from "./visual-list";
import { VisualImage } from "./visual-preview";

export type RenderJob = JobControls<
  [montage: Montage, images: Record<string, number[]>, settings: ExportSettings]
>;

interface Props {
  courseId: string;
  videoPath: string;
  view: EditView;
  timeline: TimelineView | undefined;
  lines: TranscriptLine[];
  job: RenderJob;
  assistant: Omit<Assistant, "turns">;
  visualsJob: VisualsJob;
  transitionsJob: TransitionsJob;
  autoJob: JobControls<[dynamic: boolean]>;
}

export function Editor(props: Props) {
  const { view, timeline, lines, courseId } = props;
  const { duration } = view;
  const edit = useMontage(courseId, view);
  const { cuts, titles, visuals, transitions, look } = edit;
  const [preparing, setPreparing] = useState(false);
  const [natural, setSize] = useState<{ width: number; height: number }>();
  // Taille de la vidéo produite : titres, visuels et sous-titres sont dessinés pour elle.
  const size = natural && look.vertical ? { width: 1080, height: 1920 } : natural;
  const player = useRef<HTMLVideoElement>(null);
  const [time, setTime] = useState(0);
  const [playing, setPlaying] = useState(false);
  const [preview, setPreview] = useState(true);
  const [zoom, setZoom] = useState(1);
  const [selection, setSelection] = useState<Range | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [mark, setMark] = useState<number | null>(null);
  const [tab, setTab] = useState<
    "claude" | "style" | "visuals" | "transitions" | "cuts" | "titles" | "text" | "result"
  >("claude");

  const accepted = cuts.filter((c) => c.status === "accepted");
  const pending = [...cuts, ...titles, ...visuals, ...transitions].filter(
    (c) => c.status === "pending",
  ).length;
  const applied = transitions.filter((t) => t.status === "accepted");
  const shown = titles.filter((t) => t.status === "accepted");
  const inserted = visuals.filter((v) => v.status === "accepted");
  const onScreen = visuals.filter(
    (v) => v.status !== "rejected" && time >= v.start && time < v.start + v.duration,
  );
  // À l'aperçu, les titres proposés sont visibles avant d'être acceptés.
  const overlay = titles.find(
    (t) => t.status !== "rejected" && time >= t.start && time < t.start + t.duration,
  );
  const removed = accepted.reduce((total, c) => total + (c.end - c.start), 0);
  const running = props.job.current?.courseId === courseId;

  // Suit la lecture et, en aperçu, saute les passages coupés.
  useEffect(() => {
    if (!playing) return;
    // Un minuteur, et non requestAnimationFrame : il continue si la fenêtre est masquée.
    const timer = window.setInterval(() => {
      const video = player.current;
      if (!video) return;
      const cut =
        preview &&
        accepted.find((c) => video.currentTime >= c.start && video.currentTime < c.end - 0.05);
      if (cut) video.currentTime = cut.end;
      setTime(video.currentTime);
    }, 40);
    return () => window.clearInterval(timer);
  });

  function seek(seconds: number) {
    const value = Math.max(0, Math.min(duration, seconds));
    if (player.current) player.current.currentTime = value;
    setTime(value);
  }

  function toggle() {
    const video = player.current;
    if (!video) return;
    if (video.paused) void video.play();
    else video.pause();
  }

  function addCut(range: Range) {
    const cut: Cut = {
      id: `manual-${Date.now()}`,
      start: Math.round(range.start * 10) / 10,
      end: Math.round(range.end * 10) / 10,
      reason: "",
      confidence: null,
      impact: "",
      origin: "manual",
      key: null,
      status: "accepted",
    };
    if (cut.end - cut.start < 0.1) return;
    edit.set({ cuts: [...cuts, cut] });
    setSelection(null);
    setMark(null);
    setSelected(cut.id);
    setTab("cuts");
  }

  const change = (id: string, patch: Partial<Cut>) =>
    edit.set({ cuts: cuts.map((c) => (c.id === id ? { ...c, ...patch } : c)) });
  const remove = (id: string) => edit.set({ cuts: cuts.filter((c) => c.id !== id) });
  const changeTitle = (id: string, patch: Partial<Title>) =>
    edit.set({ titles: titles.map((t) => (t.id === id ? { ...t, ...patch } : t)) });

  function addTitle() {
    const title: Title = {
      id: `manual-${Date.now()}`,
      start: Math.round(time * 10) / 10,
      duration: 4,
      text: "Nouveau titre",
      origin: "manual",
      key: null,
      status: "accepted",
    };
    edit.set({ titles: [...titles, title] });
  }

  const changeVisual = (id: string, patch: Partial<Visual>) =>
    edit.set({ visuals: visuals.map((v) => (v.id === id ? { ...v, ...patch } : v)) });

  const changeTransition = (id: string, patch: Partial<Transition>) =>
    edit.set({ transitions: transitions.map((t) => (t.id === id ? { ...t, ...patch } : t)) });

  function addTransition() {
    const start = Math.round(time * 10) / 10;
    // Au début et à la fin, le seul type qui a un sens.
    const kind = start < 0.1 ? "fade_in" : start > duration - 0.5 ? "fade_out" : "dissolve";
    const transition: Transition = {
      id: `manual-${Date.now()}`,
      origin: "manual",
      key: null,
      status: "accepted",
      start: kind === "fade_out" ? duration : start,
      kind,
      duration: 0.6,
      audio: kind === "dissolve" ? "keep" : "fade",
      reason: "",
      warnings: [],
    };
    edit.set({ transitions: [...transitions, transition] });
  }

  /** Décide d'un coup de toutes les propositions encore en attente. */
  function decideAll(status: "accepted" | "rejected") {
    const apply = <T extends Cut | Title | Visual | Transition>(item: T) =>
      item.status === "pending" ? { ...item, status } : item;
    edit.set({
      cuts: cuts.map(apply),
      titles: titles.map(apply),
      visuals: visuals.map(apply),
      transitions: transitions.map(apply),
    });
  }

  async function exportVideo(settings: ExportSettings) {
    if (!size || preparing) return;
    setTab("result");
    setPreparing(true);
    try {
      const images: Record<string, number[]> = {};
      for (const title of shown) {
        images[title.id] = await titlePng(title.text, size.width, size.height);
      }
      for (const visual of inserted) {
        images[visual.id] = await visualPng(visual, size.width, size.height);
        if (visual.reveal && !visual.image) {
          for (let k = 1; k < visual.items.length; k++) {
            images[`${visual.id}#${k}`] = await visualPng(visual, size.width, size.height, k);
          }
        }
      }
      const animated = settings.subtitles === "animated";
      if (animated || settings.subtitles === "burned") {
        const cues = await subtitleCues(courseId, cuts, animated);
        // Image 0 : bande vide, affichée entre deux sous-titres.
        for (const [index, cue] of [{ text: "", active: -1 }, ...cues].entries()) {
          const png = animated
            ? await captionPng(cue.text, cue.active ?? -1, size.width, size.height)
            : await subtitlePng(cue.text, size.width, size.height);
          await stageSubtitle(courseId, index, png);
        }
      }
      const montage = { cuts, titles, visuals, transitions, look };
      props.job.start(courseId, montage, images, settings);
    } catch (reason) {
      const message = (reason as { message?: string }).message ?? String(reason);
      toast.error("Export impossible", { description: message });
    } finally {
      setPreparing(false);
    }
  }

  /** Couper la sélection, sinon refuser ou supprimer la coupe choisie. */
  function cutOrDelete() {
    if (selection) return addCut(selection);
    const cut = cuts.find((c) => c.id === selected);
    if (cut?.origin === "manual") remove(cut.id);
    else if (cut) change(cut.id, { status: "rejected" });
    else toast.info("Sélectionnez d'abord un passage sur la ligne de temps.");
  }

  function markEnd() {
    if (mark === null || time - mark < 0.1) {
      toast.error("Placez d'abord le début (touche I), puis avancez.");
      return;
    }
    setSelection({ start: mark, end: time });
  }

  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      const target = event.target as HTMLElement;
      if (target.closest("input, textarea, select, [role=alertdialog]")) return;
      const key = event.key.toLowerCase();
      if (event.metaKey && key === "z") {
        if (event.shiftKey) edit.redo();
        else edit.undo();
      } else if (event.metaKey || event.ctrlKey || event.altKey) return;
      else if (key === " " && !target.closest("button")) toggle();
      else if (key === "arrowleft") seek(time - (event.shiftKey ? 0.1 : 2));
      else if (key === "arrowright") seek(time + (event.shiftKey ? 0.1 : 2));
      else if (key === "i") setMark(time);
      else if (key === "o") markEnd();
      else if (key === "x" || key === "delete" || key === "backspace") cutOrDelete();
      else if (key === "escape") {
        setSelection(null);
        setMark(null);
      } else return;
      event.preventDefault();
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  const select = (id: string) => {
    setSelected(id);
    setSelection(null);
    setTab("cuts");
  };

  const picture = overlay && size && drawTitle(overlay.text, size.width, size.height);
  const tabs = [
    { id: "claude", label: "Claude" },
    { id: "style", label: "Style" },
    { id: "visuals", label: `Visuels (${visuals.length})` },
    { id: "transitions", label: `Transitions (${transitions.length})` },
    { id: "cuts", label: `Coupes (${cuts.length})` },
    { id: "titles", label: `Titres (${titles.length})` },
    { id: "text", label: "Texte" },
    { id: "result", label: "Résultat" },
  ] as const;

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3">
      <div className="flex min-h-0 flex-1 gap-3">
        <div className="[container-type:size] flex min-w-0 flex-1 items-center justify-center">
          <div
            className="relative"
            style={{
              width: `min(100cqw, calc(100cqh * ${size ? size.width / size.height : 16 / 9}))`,
              aspectRatio: size ? `${size.width} / ${size.height}` : "16 / 9",
            }}
          >
            <video
              ref={player}
              src={convertFileSrc(props.videoPath)}
              preload="auto"
              onClick={toggle}
              // Affiche la première image au lieu d'un cadre noir.
              onLoadedMetadata={(e) => {
                const video = e.currentTarget;
                setSize({ width: video.videoWidth, height: video.videoHeight });
                video.currentTime = 0.01;
              }}
              onPlay={() => setPlaying(true)}
              onPause={() => setPlaying(false)}
              onSeeked={(e) => setTime(e.currentTarget.currentTime)}
              className={`bg-card size-full rounded-md border ${look.vertical ? "object-cover" : ""}`}
              style={{ objectPosition: `${look.focus * 100}% 50%` }}
            />
            {size &&
              onScreen.map((v) => {
                const zone = ZONES[v.position];
                return (
                  <VisualImage
                    key={v.id}
                    visual={v}
                    {...size}
                    className="animate-in fade-in pointer-events-none absolute duration-300"
                    style={{
                      left: `${zone.x * 100}%`,
                      top: `${zone.y * 100}%`,
                      width: `${zone.w * 100}%`,
                    }}
                  />
                );
              })}
            {picture && size && (
              <img
                src={picture.toDataURL()}
                alt={overlay.text}
                className="pointer-events-none absolute"
                style={{
                  left: "4%",
                  top: "6%",
                  width: `${(picture.width / size.width) * 100}%`,
                }}
              />
            )}
          </div>
        </div>

        <aside className="bg-card flex w-96 shrink-0 flex-col rounded-md border">
          <div role="tablist" className="flex flex-wrap gap-1 border-b p-1">
            {tabs.map((t) => (
              <Button
                key={t.id}
                role="tab"
                aria-selected={tab === t.id}
                size="sm"
                className="px-2 text-xs"
                variant={tab === t.id ? "secondary" : "ghost"}
                onClick={() => setTab(t.id)}
              >
                {t.label}
              </Button>
            ))}
          </div>
          {pending > 0 && (
            <div className="flex flex-wrap items-center gap-2 border-b p-2 text-xs">
              <span className="text-warning mr-auto">{pending} proposition(s) à décider</span>
              <Button size="sm" onClick={() => decideAll("accepted")}>
                Tout accepter
              </Button>
              <Button size="sm" variant="secondary" onClick={() => decideAll("rejected")}>
                Tout refuser
              </Button>
            </div>
          )}
          <div className="min-h-0 flex-1 overflow-y-auto p-3">
            {tab === "claude" && (
              <AssistantPanel courseId={courseId} turns={view.turns} {...props.assistant} />
            )}
            {tab === "style" && (
              <StylePanel
                courseId={courseId}
                look={look}
                job={props.autoJob}
                onChange={(patch) => edit.set({ look: { ...look, ...patch } })}
              />
            )}
            {tab === "visuals" && (
              <VisualList
                courseId={courseId}
                visuals={visuals}
                reply={view.visualReply}
                hasText={props.assistant.hasText}
                job={props.visualsJob}
                size={size}
                duration={duration}
                time={time}
                onSeek={seek}
                onAdd={(visual) => edit.set({ visuals: [...visuals, visual] })}
                onChange={changeVisual}
                onRemove={(id) => edit.set({ visuals: visuals.filter((v) => v.id !== id) })}
              />
            )}
            {tab === "transitions" && (
              <TransitionList
                courseId={courseId}
                transitions={transitions}
                cuts={cuts}
                look={look}
                reply={view.transitionReply}
                hasText={props.assistant.hasText}
                job={props.transitionsJob}
                duration={duration}
                onAdd={addTransition}
                onSeek={seek}
                onChange={changeTransition}
                onRemove={(id) => edit.set({ transitions: transitions.filter((t) => t.id !== id) })}
              />
            )}
            {tab === "titles" && (
              <TitleList
                titles={titles}
                duration={duration}
                onAdd={addTitle}
                onSeek={seek}
                onChange={changeTitle}
                onRemove={(id) => edit.set({ titles: titles.filter((t) => t.id !== id) })}
              />
            )}
            {tab === "cuts" && (
              <CutList
                cuts={cuts}
                lines={lines}
                duration={duration}
                selected={selected}
                onSelect={(cut) => {
                  select(cut.id);
                  seek(Math.max(0, cut.start - 1));
                }}
                onChange={change}
                onRemove={remove}
              />
            )}
            {tab === "text" &&
              (lines.length === 0 ? (
                <p className="text-muted-foreground text-sm">
                  Transcrivez la vidéo dans Post-production pour monter à partir du texte.
                </p>
              ) : (
                <ul className="space-y-1">
                  {lines.map((line, i) => {
                    const gone = accepted.some((c) => c.start <= line.start && c.end >= line.end);
                    const current = time >= line.start && time < line.end;
                    return (
                      <li key={i}>
                        <button
                          type="button"
                          onClick={() => {
                            seek(line.start);
                            setSelected(null);
                            setSelection({ start: line.start, end: Math.min(line.end, duration) });
                          }}
                          className={`hover:bg-accent focus-visible:ring-ring w-full rounded p-2 text-left text-sm outline-none focus-visible:ring-2 ${current ? "bg-accent" : ""} ${gone ? "text-muted-foreground line-through" : ""}`}
                        >
                          {line.text}
                        </button>
                      </li>
                    );
                  })}
                </ul>
              ))}
            {tab === "result" && <ExportList courseId={courseId} files={view.exports} />}
          </div>
        </aside>
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <Button size="icon" variant="ghost" aria-label="Revenir au début" onClick={() => seek(0)}>
          <SkipBack aria-hidden />
        </Button>
        <Button size="icon" aria-label={playing ? "Pause" : "Lecture"} onClick={toggle}>
          {playing ? <Pause aria-hidden /> : <Play aria-hidden />}
        </Button>
        <span className="w-28 text-sm tabular-nums">
          {formatDuration(time * 1000)} / {formatDuration(duration * 1000)}
        </span>
        <Button variant="secondary" size="sm" title="Touche I" onClick={() => setMark(time)}>
          Début{mark !== null && ` : ${mark.toFixed(1)} s`}
        </Button>
        <Button variant="secondary" size="sm" title="Touche O" onClick={markEnd}>
          Fin
        </Button>
        <Button size="sm" title="Touche X" disabled={!selection} onClick={cutOrDelete}>
          <Scissors aria-hidden />
          Couper
        </Button>
        <Button
          size="icon"
          variant="ghost"
          aria-label="Annuler"
          title="⌘Z"
          disabled={!edit.canUndo}
          onClick={edit.undo}
        >
          <Undo2 aria-hidden />
        </Button>
        <Button
          size="icon"
          variant="ghost"
          aria-label="Rétablir"
          title="⇧⌘Z"
          disabled={!edit.canRedo}
          onClick={edit.redo}
        >
          <Redo2 aria-hidden />
        </Button>
        <label className="flex items-center gap-2 text-sm">
          <input
            type="checkbox"
            checked={preview}
            onChange={(e) => setPreview(e.target.checked)}
            className="accent-primary size-4"
          />
          Sauter les coupes
        </label>
        <div className="ml-auto flex items-center gap-2">
          <ZoomOut aria-hidden className="size-4" />
          <input
            type="range"
            aria-label="Zoom de la ligne de temps"
            min={1}
            max={Math.max(4, Math.min(40, Math.round(duration / 10)))}
            value={zoom}
            onChange={(e) => setZoom(Number(e.target.value))}
            className="accent-primary w-28"
          />
          <ZoomIn aria-hidden className="size-4" />
        </div>
      </div>

      <Timeline
        duration={duration}
        time={time}
        zoom={zoom}
        peaks={timeline?.peaks ?? []}
        filmstrip={timeline ? convertFileSrc(timeline.filmstrip) : null}
        cuts={cuts}
        titles={titles}
        visuals={visuals}
        transitions={transitions}
        selection={selection}
        selectedCut={selected}
        onSeek={seek}
        onSelect={(range) => {
          setSelection(range);
          if (range) setSelected(null);
        }}
        onSelectCut={select}
        onResize={(id, range) =>
          change(id, {
            start: Math.round(range.start * 10) / 10,
            end: Math.round(range.end * 10) / 10,
          })
        }
      />

      <div className="flex flex-wrap items-center gap-3">
        <p className="text-muted-foreground text-xs">
          Espace : lecture · ← → : 2 s (⇧ : 0,1 s) · I / O : début et fin · X : couper · ⌘Z :
          annuler
        </p>
        <p className="ml-auto text-sm">
          {accepted.length} coupe(s) · {shown.length} titre(s) · {inserted.length} visuel(s) ·{" "}
          {applied.length} transition(s) · durée finale{" "}
          {formatDuration(Math.max(0, duration - removed) * 1000)}
        </p>
        {running ? (
          <div className="w-52">
            <ProgressBar label="Montage" value={props.job.current!.progress} />
          </div>
        ) : (
          <ExportDialog
            summary={`${accepted.length} coupe(s), ${shown.length} titre(s), ${inserted.length} visuel(s) et ${applied.length} transition(s) seront appliqués à une nouvelle vidéo. L'original reste intact.${pending ? ` ${pending} proposition(s) sans décision seront ignorées.` : ""}`}
            hasText={props.assistant.hasText}
            animated={look.vertical}
            onExport={(settings) => void exportVideo(settings)}
            trigger={
              <Button disabled={preparing || !size || !!props.job.current}>
                {preparing ? "Préparation…" : "Exporter la vidéo"}
              </Button>
            }
          />
        )}
      </div>
    </div>
  );
}
