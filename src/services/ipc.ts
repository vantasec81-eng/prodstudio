import { invoke } from "@tauri-apps/api/core";
import type {
  AnalysisView,
  AppError,
  ClaudeStatus,
  Cue,
  Cut,
  ExportSettings,
  EditView,
  TimelineView,
  Montage,
  Transition,
  Look,
  AppStatus,
  CaptureConfig,
  Devices,
  Library,
  TranscriptView,
} from "@/types/app";

function toAppError(error: unknown): AppError {
  if (typeof error === "object" && error !== null && "code" in error && "message" in error) {
    return error as AppError;
  }
  return { code: "unknown", message: String(error) };
}

/** Point de passage unique vers Rust : toute erreur ressort au format AppError. */
async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw toAppError(error);
  }
}

export const getAppStatus = () => call<AppStatus>("get_app_status");
export const listLibrary = () => call<Library>("list_library");
export const createCourse = (title: string, description: string) =>
  call<string>("create_course", { title, description });
export const updateCourse = (id: string, title: string, description: string) =>
  call<void>("update_course", { id, title, description });
export const deleteCourse = (id: string) => call<void>("delete_course", { id });
export const openCourseFolder = (id: string) => call<void>("open_course_folder", { id });
export const restoreCourse = (id: string) => call<void>("restore_course", { id });
export const listDevices = () => call<Devices>("list_devices");
export const startPreview = (config: CaptureConfig) => call<void>("start_preview", { config });
export const startRecording = (config: CaptureConfig, title: string) =>
  call<string>("start_recording", { config, title });
export const pauseRecording = () => call<void>("pause_recording");
export const resumeRecording = () => call<void>("resume_recording");
export const stopCapture = () => call<void>("stop_capture");
export const composeCourse = (id: string) => call<void>("compose_course", { id });
export const getTranscript = (id: string) => call<TranscriptView>("get_transcript", { id });
export const correctTranscript = (id: string, index: number, text: string) =>
  call<void>("correct_transcript", { id, index, text });
export const transcribeCourse = (id: string, model: string) =>
  call<void>("transcribe_course", { id, model });
export const claudeStatus = () => call<ClaudeStatus>("claude_status");
export const getAnalysis = (id: string) => call<AnalysisView>("get_analysis", { id });
export const analyzeCourse = (id: string) => call<void>("analyze_course", { id });
export const cancelAnalysis = () => call<void>("cancel_analysis");
export const getEdit = (id: string) => call<EditView>("get_edit", { id });
export const saveEdit = (id: string, montage: Montage) => call<void>("save_edit", { id, montage });
export const renderEdit = (
  id: string,
  montage: Montage,
  images: Record<string, number[]>,
  settings: ExportSettings,
) => call<void>("render_edit", { id, montage, images, settings });
export const proposeVisuals = (id: string, instruction: string) =>
  call<void>("propose_visuals", { id, instruction });
export const subtitleCues = (id: string, cuts: Cut[], animated: boolean) =>
  call<Cue[]>("subtitle_cues", { id, cuts, animated });
export const stageSubtitle = (id: string, index: number, png: number[]) =>
  call<void>("stage_subtitle", { id, index, png });
export const revealExport = (id: string, name: string) => call<void>("reveal_export", { id, name });
export const copyExport = (id: string, name: string) => call<string>("copy_export", { id, name });
export const askAssistant = (id: string, instruction: string) =>
  call<void>("ask_assistant", { id, instruction });
export const getTimeline = (id: string) => call<TimelineView>("get_timeline", { id });
export const proposeTransitions = (id: string, instruction: string) =>
  call<void>("propose_transitions", { id, instruction });
export const previewTransition = (id: string, cuts: Cut[], transition: Transition, look: Look) =>
  call<string>("preview_transition", { id, cuts, transition, look });
export const importVideo = () => call<void>("import_video");
export const autoEdit = (id: string, dynamic: boolean) => call<void>("auto_edit", { id, dynamic });
