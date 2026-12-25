use serde_json::json;
use tauri::{AppHandle, Emitter, Manager, State};

use super::analysis::{ask, content, start_job, Halt};
use super::edit::{describe, describe_transitions, describe_visuals, junctions};
use crate::{claude, errors::AppError, media, media::transcribe, AppState};

#[tauri::command(async)]
pub fn ask_assistant(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    instruction: String,
) -> Result<(), AppError> {
    let instruction = instruction.trim().to_string();
    if instruction.is_empty() || instruction.chars().count() > 2000 {
        return Err(AppError::Invalid(
            "écrivez une demande de 2000 caractères au plus".into(),
        ));
    }
    start_job(
        app,
        &state,
        id,
        "claude-assistant",
        "assist",
        move |app, request| {
            let (content, duration, source) = content(request)?;
            let mut conversation = claude::conversation(&request.project, &source);
            let prompt = claude::assistant_prompt(
                &content,
                &describe(&request.project, &source)?,
                &conversation.turns,
                &instruction,
            );
            let value = match ask(
                app,
                request,
                &prompt,
                claude::ASSISTANT_SCHEMA,
                "assistant-request.txt",
            )? {
                Ok(value) => value,
                Err(halt) => return Ok(Some(halt)),
            };
            conversation
                .turns
                .push(claude::parse_turn(value, &instruction, duration)?);
            claude::save_conversation(&request.project, &conversation)?;
            Ok::<Option<Halt>, AppError>(None)
        },
    )
}

/// Demande à Claude des supports visuels pour ce cours.
#[tauri::command(async)]
pub fn propose_visuals(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    instruction: String,
) -> Result<(), AppError> {
    let instruction = instruction.trim().to_string();
    if instruction.chars().count() > 2000 {
        return Err(AppError::Invalid("demande trop longue".into()));
    }
    start_job(
        app,
        &state,
        id,
        "claude-visuals",
        "visuals",
        move |app, request| {
            let (content, duration, source) = content(request)?;
            let prompt = claude::visuals_prompt(
                &content,
                &describe_visuals(&request.project, &source),
                &instruction,
            );
            let value = match ask(
                app,
                request,
                &prompt,
                claude::VISUALS_SCHEMA,
                "visuals-request.txt",
            )? {
                Ok(value) => value,
                Err(halt) => return Ok(Some(halt)),
            };
            let mut proposals = claude::load_visuals(&request.project, &source);
            claude::add_visuals(&mut proposals, value, duration, &content)?;
            claude::save_visuals(&request.project, &proposals)?;
            Ok::<Option<Halt>, AppError>(None)
        },
    )
}

/// Analyse les scènes sur ce Mac, puis demande à Claude où placer des transitions.
#[tauri::command(async)]
pub fn propose_transitions(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    instruction: String,
) -> Result<(), AppError> {
    let instruction = instruction.trim().to_string();
    if instruction.chars().count() > 2000 {
        return Err(AppError::Invalid("demande trop longue".into()));
    }
    start_job(
        app,
        &state,
        id,
        "claude-transitions",
        "transitions",
        move |app, request| {
            let (content, duration, source) = content(request)?;
            let scenes = media::transitions::scene_changes(request.video())?;
            let chapters = claude::load(&request.project)?
                .filter(|a| a.source == source)
                .map(|a| a.proposal.chapters)
                .unwrap_or_default();
            let mut breaks = scenes.clone();
            breaks.extend(chapters.iter().map(|c| c.start));
            breaks.extend(junctions(&request.project, &source)?);
            breaks.extend(
                claude::silences(request.video())
                    .iter()
                    .flat_map(|&(a, b)| [a, b]),
            );
            let chapters: String = chapters
                .iter()
                .map(|c| format!("{:.1} : {}\n", c.start, c.title))
                .collect();
            let montage = describe(&request.project, &source)?
                + &describe_transitions(&request.project, &source)?;
            let prompt =
                claude::transitions_prompt(&content, &montage, &scenes, &chapters, &instruction);
            let value = match ask(
                app,
                request,
                &prompt,
                claude::TRANSITIONS_SCHEMA,
                "transitions-request.txt",
            )? {
                Ok(value) => value,
                Err(halt) => return Ok(Some(halt)),
            };
            let mut proposals = claude::load_transitions(&request.project, &source);
            claude::add_transitions(&mut proposals, value, duration, &breaks)?;
            claude::save_transitions(&request.project, &proposals)?;
            Ok::<Option<Halt>, AppError>(None)
        },
    )
}

/// Transcrit si nécessaire, puis demande à Claude le montage complet, à valider.
#[tauri::command(async)]
pub fn auto_edit(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    dynamic: bool,
) -> Result<(), AppError> {
    let models = app
        .path()
        .app_data_dir()
        .map_err(|error| AppError::Capture(error.to_string()))?
        .join("models");
    let course = id.clone();
    start_job(
        app,
        &state,
        id,
        "claude-auto",
        "auto",
        move |app, request| {
            let video = request.video();
            let name = video.file_name().unwrap_or_default().to_string_lossy();
            let has_text = transcribe::load(&request.project)?.is_some_and(|t| t.source == name);
            let need_words = dynamic && transcribe::words(&request.project, &name).is_empty();
            if !has_text || need_words {
                let model =
                    models.join(transcribe::models(&models).pop().ok_or_else(|| {
                        AppError::Invalid("aucun modèle Whisper installé".into())
                    })?);
                let progress = |progress: f64| {
                    let _ = app.emit(
                        "auto",
                        json!({ "type": "progress", "progress": progress, "courseId": course }),
                    );
                };
                if !has_text {
                    transcribe::transcribe(video, &model, &request.project, progress)?;
                }
                if need_words {
                    transcribe::transcribe_words(video, &model, &request.project, progress)?;
                }
            }
            if dynamic {
                let (content, duration, source) = content(request)?;
                let words = transcribe::words(&request.project, &source);
                let montage = describe(&request.project, &source)?;
                let prompt = claude::dynamic_prompt(&content, &words, &montage);
                let value = match ask(
                    app,
                    request,
                    &prompt,
                    claude::DYNAMIC_SCHEMA,
                    "dynamic-request.txt",
                )? {
                    Ok(value) => value,
                    Err(halt) => return Ok(Some(halt)),
                };
                let tight = media::dynamic::tight_cuts(&claude::silences_of(video, 0.45), &words);
                claude::store_dynamic(&request.project, &source, value, duration, &tight)?;
                return Ok(None);
            }
            let (content, duration, source) = content(request)?;
            let scenes = media::transitions::scene_changes(video)?;
            let mut breaks = scenes.clone();
            breaks.extend(claude::silences(video).iter().flat_map(|&(a, b)| [a, b]));
            let montage = describe(&request.project, &source)?
                + &describe_visuals(&request.project, &source)
                + &describe_transitions(&request.project, &source)?;
            let prompt = claude::auto_prompt(&content, &montage, &scenes);
            let value = match ask(
                app,
                request,
                &prompt,
                &claude::auto_schema(),
                "auto-request.txt",
            )? {
                Ok(value) => value,
                Err(halt) => return Ok(Some(halt)),
            };
            claude::store_auto(
                &request.project,
                &source,
                value,
                duration,
                &content,
                &breaks,
            )?;
            Ok::<Option<Halt>, AppError>(None)
        },
    )
}
