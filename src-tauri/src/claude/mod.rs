//! Superviseur de Claude Code. Claude reçoit du texte et renvoie une proposition structurée : aucun
//! outil, aucun accès aux fichiers, à la base ou à la vidéo, et aucune clé API.
mod analysis;
mod assistant;
mod auto;
#[cfg(test)]
mod tests;
mod transitions;
mod visuals;

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use crate::errors::AppError;

pub use analysis::{
    course_content, load, prompt, silences, silences_of, store, Analysis, Cut as CutProposal,
    Proposal, SCHEMA,
};
pub use assistant::{
    assistant_prompt, conversation, parse_turn, save_conversation, SCHEMA as ASSISTANT_SCHEMA,
};
pub use auto::{
    dynamic_prompt, load_zooms, prompt as auto_prompt, schema as auto_schema, store as store_auto,
    store_dynamic, DYNAMIC_SCHEMA,
};
pub use transitions::{
    add_transitions, load_transitions, save_transitions, transitions_prompt, Spec as Transition,
    SCHEMA as TRANSITIONS_SCHEMA,
};
pub use visuals::{
    add_visuals, load_visuals, save_visuals, visuals_prompt, Visual, SCHEMA as VISUALS_SCHEMA,
};

/// Au-delà, on considère que la demande ne répondra plus.
const TIMEOUT: Duration = Duration::from_secs(600);

/// Variables qui feraient passer par une API facturée ou un autre fournisseur.
const FORBIDDEN_ENV: [&str; 6] = [
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
    "CLAUDE_CODE_USE_BEDROCK",
    "CLAUDE_CODE_USE_VERTEX",
    "CLAUDE_CODE_USE_FOUNDRY",
];

#[derive(Debug)]
pub enum Outcome {
    Done(Value),
    /// Limite de l'abonnement : instant de réinitialisation (secondes Unix) s'il est connu.
    Limit(Option<i64>),
    Cancelled,
}

pub fn find() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    home.map(|h| h.join(".local/bin/claude"))
        .into_iter()
        .chain(["/opt/homebrew/bin/claude", "/usr/local/bin/claude"].map(PathBuf::from))
        .find(|path| path.is_file())
}

fn command(binary: &Path) -> Command {
    let mut command = Command::new(binary);
    for name in FORBIDDEN_ENV {
        command.env_remove(name);
    }
    command
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub installed: bool,
    pub logged_in: bool,
    /// Vrai seulement pour une connexion par abonnement claude.ai.
    pub subscription: bool,
    pub plan: Option<String>,
}

pub fn status(binary: Option<&Path>) -> Status {
    let value: Value = binary
        .and_then(|binary| command(binary).args(["auth", "status"]).output().ok())
        .and_then(|output| serde_json::from_slice(&output.stdout).ok())
        .unwrap_or(Value::Null);
    // L'adresse et l'organisation ne sont volontairement pas lues.
    let logged_in = value["loggedIn"].as_bool().unwrap_or(false);
    let plan = value["subscriptionType"].as_str().map(String::from);
    Status {
        installed: binary.is_some(),
        logged_in,
        subscription: logged_in && value["authMethod"] == "claude.ai" && plan.is_some(),
        plan,
    }
}

/// Envoie `prompt` et attend la réponse conforme à `schema`. `started` reçoit le numéro du
/// processus, pour permettre l'annulation.
pub fn ask(
    binary: &Path,
    workdir: &Path,
    prompt: &str,
    schema: &str,
    started: impl FnOnce(u32),
) -> Result<Outcome, AppError> {
    let fail = |message: String| AppError::Capture(message);
    std::fs::create_dir_all(workdir)?;
    let mut child = command(binary)
        .args(["-p", "--safe-mode", "--strict-mcp-config", "--tools", ""])
        .args(["--no-session-persistence", "--verbose"])
        .args(["--output-format", "stream-json", "--json-schema", schema])
        .current_dir(workdir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    started(child.id());
    let mut stdin = child.stdin.take().ok_or(AppError::StateUnavailable)?;
    let stdout = child.stdout.take().ok_or(AppError::StateUnavailable)?;
    let mut stderr = child.stderr.take().ok_or(AppError::StateUnavailable)?;
    let errors = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stderr.read_to_string(&mut text);
        text
    });
    // Un processus déjà arrêté ferme le tuyau : l'erreur utile viendra de sa sortie.
    let _ = stdin.write_all(prompt.as_bytes());
    drop(stdin);

    let (sender, lines) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });

    let deadline = std::time::Instant::now() + TIMEOUT;
    let mut result = None;
    let mut limit = None;
    loop {
        let wait = deadline.saturating_duration_since(std::time::Instant::now());
        let line = match lines.recv_timeout(wait) {
            Ok(line) => line,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(fail("Claude n'a pas répondu en 10 minutes".into()));
            }
        };
        let Ok(event) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        match event["type"].as_str() {
            Some("rate_limit_event") => {
                let info = &event["rate_limit_info"];
                // Jamais de consommation facturée en plus de l'abonnement.
                if info["status"] == "rejected" || info["isUsingOverage"] == true {
                    limit = Some(info["resetsAt"].as_i64());
                    let _ = child.kill();
                    break;
                }
            }
            Some("result") => result = Some(event),
            _ => {}
        }
    }
    let status = child.wait()?;
    if let Some(resets_at) = limit {
        return Ok(Outcome::Limit(resets_at));
    }
    let errors = errors.join().unwrap_or_default();
    match result {
        Some(event) if event["is_error"] != true && !event["structured_output"].is_null() => {
            Ok(Outcome::Done(event["structured_output"].clone()))
        }
        Some(event) => {
            let message = event["result"].as_str().unwrap_or("réponse inexploitable");
            let lower = message.to_lowercase();
            if event["api_error_status"] == 429 || lower.contains("usage limit") {
                Ok(Outcome::Limit(None))
            } else {
                Err(fail(format!("Claude : {message}")))
            }
        }
        // Tué par un signal sans résultat : annulation demandée.
        None if status.code().is_none() => Ok(Outcome::Cancelled),
        None => Err(fail(format!(
            "Claude s'est arrêté sans réponse : {}",
            errors.lines().last().unwrap_or("cause inconnue")
        ))),
    }
}
