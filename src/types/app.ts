export interface AppStatus {
  version: string;
  dataDir: string;
  schemaVersion: number;
  freeBytes: number;
}

export type CourseStatus = "draft" | "composing" | "ready" | "failed" | "missing";

export interface Course {
  id: string;
  title: string;
  description: string;
  createdAt: string;
  status: CourseStatus;
  sizeBytes: number;
  durationMs: number | null;
  videoPath: string | null;
  hasSources: boolean;
  thumbnailPath: string | null;
}

export interface Library {
  courses: Course[];
  orphans: { id: string; sizeBytes: number }[];
}

/** Forme des erreurs renvoyées par Rust (src-tauri/src/errors). */
export interface AppError {
  code: string;
  message: string;
}

export type Corner = "top-left" | "top-right" | "bottom-left" | "bottom-right";

export interface CaptureConfig {
  sourceKind: "display" | "window";
  sourceId: number;
  cameraId: string | null;
  micId: string | null;
  height: 720 | 1080;
  corner: Corner;
  webcamSize: number;
}

interface Device<Id> {
  id: Id;
  name: string;
}

export interface Devices {
  displays: Device<number>[];
  windows: Device<number>[];
  cameras: Device<string>[];
  microphones: Device<string>[];
}

/** Événements émis par l'assistant de capture. */
export type CaptureEvent =
  | { type: "state"; state: "preview" | "recording" | "paused" }
  | { type: "tick"; elapsed: number; level?: number }
  | { type: "frame"; source: "screen" | "camera"; jpeg: string }
  | { type: "segment"; number: number; duration: number }
  | { type: "done"; duration: number }
  | { type: "warning" | "error"; message: string };

export type JobEvent = { courseId: string } & (
  { type: "progress"; progress: number } | { type: "done" } | { type: "error"; message: string }
);

export interface TranscriptLine {
  start: number;
  end: number;
  text: string;
}

export interface TranscriptView {
  transcript: {
    language: string;
    model: string;
    source: string;
    segments: TranscriptLine[];
  } | null;
  models: string[];
  modelsDir: string;
}

export interface Proposal {
  summary: string;
  objectives: string[];
  chapters: { start: number; title: string }[];
  cuts: { start: number; end: number; reason: string; confidence: number; impact: string }[];
  issues: { time: number; quote: string; note: string }[];
  introduction: string;
  conclusion: string;
}

export interface AnalysisView {
  analysis: { source: string; rejected: number; proposal: Proposal } | null;
  lastJob: { status: string; detail: string | null } | null;
}

export interface ClaudeStatus {
  installed: boolean;
  loggedIn: boolean;
  subscription: boolean;
  plan: string | null;
}

export interface Cut {
  id: string;
  start: number;
  end: number;
  reason: string;
  confidence: number | null;
  impact: string;
  origin: "claude" | "manual";
  key: string | null;
  status: "pending" | "accepted" | "rejected";
}

export interface EditView {
  duration: number;
  cuts: Cut[];
  titles: Title[];
  visuals: Visual[];
  turns: Turn[];
  visualReply: string;
  transitions: Transition[];
  transitionReply: string;
  look: Look;
  exports: ExportFile[];
}

export interface TimelineView {
  peaks: number[];
  filmstrip: string;
}

export interface Title {
  id: string;
  start: number;
  duration: number;
  text: string;
  origin: "claude" | "manual";
  key: string | null;
  status: "pending" | "accepted" | "rejected";
}

export interface Turn {
  instruction: string;
  reply: string;
  cuts: number;
  titles: number;
  rejected: number;
}

export type Quality = "source" | "1080p" | "720p";
export type SubtitleMode = "none" | "file" | "track" | "burned" | "animated";

export interface ExportSettings {
  quality: Quality;
  subtitles: SubtitleMode;
}

export interface ExportFile {
  path: string;
  name: string;
  size: number;
  created: string | null;
  resolution: string | null;
}

export interface Cue {
  start: number;
  end: number;
  text: string;
  /** Mot à mettre en évidence (sous-titres animés). */
  active?: number;
}

export type VisualKind = "flow" | "tree" | "timeline" | "comparison" | "cards";
export type VisualPosition = "left" | "right" | "full";

export interface VisualItem {
  label: string;
  detail: string;
  icon: string;
  column: number;
}

export interface VisualSpec {
  kind: VisualKind;
  title: string;
  columns: string[];
  items: VisualItem[];
}

export interface Visual extends VisualSpec {
  id: string;
  origin: "claude" | "image";
  key: string | null;
  status: "pending" | "accepted" | "rejected";
  zoom: boolean;
  /** Éléments affichés l'un après l'autre. */
  reveal: boolean;
  /** Image importée, en `data:`. */
  image: string | null;
  start: number;
  duration: number;
  position: VisualPosition;
  reason: string;
  quote: string;
  warnings: string[];
}

export interface Montage {
  cuts: Cut[];
  titles: Title[];
  visuals: Visual[];
  transitions: Transition[];
  look: Look;
}

export interface Look {
  /** Sortie 9:16. */
  vertical: boolean;
  /** Zooms sur le visage. */
  punch: boolean;
  /** Position du cadrage vertical, de 0 (gauche) à 1 (droite). */
  focus: number;
}

export type TransitionKind =
  "cut" | "fade_in" | "fade_out" | "dissolve" | "slide" | "zoom_in" | "zoom_out" | "wipe";
export type TransitionAudio = "keep" | "fade" | "duck";

export interface Transition {
  id: string;
  origin: "claude" | "manual";
  key: string | null;
  status: "pending" | "accepted" | "rejected";
  /** Instant dans la vidéo source. */
  start: number;
  kind: TransitionKind;
  duration: number;
  audio: TransitionAudio;
  reason: string;
  warnings: string[];
}
