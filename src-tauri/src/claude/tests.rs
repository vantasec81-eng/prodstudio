use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use serde_json::json;

use super::transitions::TransitionProposals;
use super::visuals::VisualProposals;
use super::*;
use crate::media::transcribe::Line;

fn sandbox(name: &str) -> PathBuf {
    let base = std::env::temp_dir().join(format!("pcs-claude-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    base
}

/// Exécute un faux Claude Code.
fn fake(name: &str, script: &str) -> Result<Outcome, AppError> {
    let base = sandbox(name);
    let binary = base.join("claude.sh");
    std::fs::write(&binary, format!("#!/bin/sh\n{script}\n")).unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();
    let outcome = ask(&binary, &base.join("work"), "bonjour", "{}", |_| {});
    std::fs::remove_dir_all(base).unwrap();
    outcome
}

#[test]
fn reads_the_structured_result() {
    let outcome = fake(
        "ok",
        r#"cat >/dev/null; echo '{"type":"result","is_error":false,"structured_output":{"a":1}}'"#,
    );
    assert!(matches!(outcome, Ok(Outcome::Done(v)) if v == json!({"a":1})));
}

#[test]
fn stops_on_limit_or_paid_overage() {
    for (name, info) in [
        ("limit", r#"{"status":"rejected","resetsAt":123}"#),
        (
            "overage",
            r#"{"status":"allowed","isUsingOverage":true,"resetsAt":123}"#,
        ),
    ] {
        let script = format!("cat >/dev/null; echo '{{\"type\":\"rate_limit_event\",\"rate_limit_info\":{info}}}'; exec sleep 30");
        assert!(
            matches!(fake(name, &script), Ok(Outcome::Limit(Some(123)))),
            "{name}"
        );
    }
}

#[test]
fn reports_errors_and_cancellation() {
    let error = fake(
        "err",
        r#"cat >/dev/null; echo '{"type":"result","is_error":true,"result":"non connecté"}'"#,
    );
    assert!(error.unwrap_err().to_string().contains("non connecté"));
    assert!(matches!(
        fake("kill", "cat >/dev/null; kill -TERM $$"),
        Ok(Outcome::Cancelled)
    ));
    assert!(fake("crash", "cat >/dev/null; echo boum >&2; exit 2")
        .unwrap_err()
        .to_string()
        .contains("boum"));
}

#[test]
fn never_passes_an_api_key_and_gives_claude_no_tools() {
    std::env::set_var("ANTHROPIC_API_KEY", "factice");
    let outcome = fake(
        "env",
        r#"cat >/dev/null
[ -z "$ANTHROPIC_API_KEY" ] || exit 3
case "$*" in *"--safe-mode --strict-mcp-config --tools  --no-session"*) ;; *) exit 4;; esac
echo '{"type":"result","is_error":false,"structured_output":true}'"#,
    );
    std::env::remove_var("ANTHROPIC_API_KEY");
    assert!(matches!(outcome, Ok(Outcome::Done(_))), "{outcome:?}");
}

#[test]
fn rejects_proposals_outside_the_video() {
    let value = json!({
        "summary": "s", "objectives": [], "issues": [], "introduction": "", "conclusion": "",
        "chapters": [{"start": 0, "title": "A"}, {"start": 999, "title": "B"}],
        "cuts": [
            {"start": 5, "end": 8, "reason": "r", "confidence": 0.9, "impact": ""},
            {"start": 8, "end": 5, "reason": "r", "confidence": 0.9, "impact": ""},
            {"start": 1, "end": 70, "reason": "r", "confidence": 0.9, "impact": ""},
            {"start": 1, "end": 2, "reason": "r", "confidence": 7, "impact": ""}
        ]
    });
    let (proposal, rejected) = Proposal::parse(value, 60.0).unwrap();
    assert_eq!(
        (proposal.cuts.len(), proposal.chapters.len(), rejected),
        (1, 1, 4)
    );
    assert!(Proposal::parse(json!({"summary": 1}), 60.0).is_err());
}

#[test]
fn prompt_contains_only_the_expected_data() {
    let lines = [Line {
        start: 0.0,
        end: 4.0,
        text: "Bonjour".into(),
    }];
    let text = prompt("Linux", "Bases", 10.0, &lines, &[(4.0, 7.5)]);
    assert!(
        text.contains("[0.0-4.0] Bonjour") && text.contains("[4.0-7.5]") && text.contains("Linux")
    );
    assert!(!text.contains("/Users/"));
}

/// Vrai appel, avec un texte inventé : consomme un peu de quota.
/// `cargo test --manifest-path src-tauri/Cargo.toml -- --ignored real_claude`
#[test]
#[ignore]
fn real_claude_returns_a_valid_proposal() {
    let base = sandbox("real");
    let lines = [
        Line {
            start: 0.0,
            end: 4.0,
            text: "Bonjour, aujourd'hui nous voyons la commande ls.".into(),
        },
        Line {
            start: 4.0,
            end: 9.0,
            text: "Euh, attendez, mon téléphone sonne.".into(),
        },
        Line {
            start: 12.0,
            end: 20.0,
            text: "La commande ls affiche la liste des fichiers.".into(),
        },
    ];
    let text = prompt("Linux", "", 20.0, &lines, &[(9.0, 12.0)]);
    let binary = find().expect("Claude Code absent");
    let Outcome::Done(value) = ask(&binary, &base, &text, SCHEMA, |_| {}).unwrap() else {
        panic!("pas de réponse");
    };
    let (proposal, rejected) = Proposal::parse(value, 20.0).unwrap();
    println!("rejetés={rejected} {proposal:#?}");
    assert!(!proposal.cuts.is_empty() && !proposal.summary.is_empty());
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn assistant_keeps_only_allowed_operations() {
    let value = json!({"reply": "ok",
        "cuts": [{"start": 1, "end": 3, "reason": "r", "confidence": 1, "impact": ""},
                 {"start": 1, "end": 99, "reason": "r", "confidence": 1, "impact": ""}],
        "titles": [{"start": 0, "duration": 4, "text": "Intro"},
                   {"start": 0, "duration": 60, "text": "trop long"},
                   {"start": 0, "duration": 4, "text": "  "}]});
    let turn = parse_turn(value, "demande", 10.0).unwrap();
    assert_eq!(
        (turn.cuts.len(), turn.titles.len(), turn.rejected),
        (1, 1, 3)
    );
    let prompt = assistant_prompt("<cours/>\n", "coupe 1-3 refusée\n", &[turn], "plus court");
    assert!(prompt.ends_with("plus court\n") && prompt.contains("coupe 1-3 refusée"));
}

/// Vrai appel à l'assistant, avec un texte inventé.
#[test]
#[ignore]
fn real_assistant_proposes_titles_and_cuts() {
    let base = sandbox("assistant");
    let lines = [
        Line {
            start: 0.0,
            end: 4.0,
            text: "Bonjour, nous voyons la commande ls.".into(),
        },
        Line {
            start: 4.0,
            end: 9.0,
            text: "Euh, attendez, mon téléphone sonne.".into(),
        },
        Line {
            start: 12.0,
            end: 20.0,
            text: "La commande ls affiche la liste des fichiers.".into(),
        },
    ];
    let content = course_content("Linux", "", 20.0, &lines, &[(9.0, 12.0)]);
    let text = assistant_prompt(
        &content,
        "",
        &[],
        "Coupe l'interruption et ajoute un titre au début.",
    );
    let Outcome::Done(value) =
        ask(&find().unwrap(), &base, &text, ASSISTANT_SCHEMA, |_| {}).unwrap()
    else {
        panic!("pas de réponse");
    };
    let turn = parse_turn(value, "x", 20.0).unwrap();
    println!("{turn:#?}");
    assert!(!turn.cuts.is_empty() && !turn.titles.is_empty());
    std::fs::remove_dir_all(base).unwrap();
}

fn visual(start: f64, title: &str, label: &str, quote: &str) -> serde_json::Value {
    json!({"start": start, "duration": 5, "position": "right", "kind": "flow", "title": title,
        "columns": [], "reason": "r", "quote": quote,
        "items": [{"label": label, "detail": "", "icon": "none", "column": 0}]})
}

#[test]
fn visuals_are_validated_and_checked_against_the_course() {
    let course = "[0.0-4.0] La commande ls affiche la liste des fichiers.";
    let value = json!({"reply": "ok", "visuals": [
        visual(1.0, "La commande ls", "Liste", "la commande ls affiche"),
        visual(2.0, "Version 42", "Liste", "une phrase inventée"),
        visual(99.0, "Hors vidéo", "x", "ls"),
        visual(1.0, "", "x", "ls"),
    ]});
    let mut proposals = VisualProposals::default();
    add_visuals(&mut proposals, value, 10.0, course).unwrap();
    assert_eq!((proposals.visuals.len(), proposals.rejected), (2, 2));
    assert!(proposals.visuals[0].warnings.is_empty());
    let warnings = proposals.visuals[1].warnings.join(" ");
    assert!(
        warnings.contains("42") && warnings.contains("phrase citée"),
        "{warnings}"
    );
}

/// Vrai appel, avec un texte inventé.
#[test]
#[ignore]
fn real_claude_proposes_visuals() {
    let base = sandbox("visuals");
    let lines = [
        Line {
            start: 0.0,
            end: 6.0,
            text:
                "Pour publier un site, on écrit le code, puis on le teste, puis on le met en ligne."
                    .into(),
        },
        Line {
            start: 6.0,
            end: 12.0,
            text: "Retenez bien cet ordre : écrire, tester, mettre en ligne.".into(),
        },
    ];
    let content = course_content("Publier un site", "", 12.0, &lines, &[]);
    let prompt = visuals_prompt(&content, "", "");
    let Outcome::Done(value) =
        ask(&find().unwrap(), &base, &prompt, VISUALS_SCHEMA, |_| {}).unwrap()
    else {
        panic!("pas de réponse");
    };
    let mut proposals = VisualProposals::default();
    add_visuals(&mut proposals, value, 12.0, &content).unwrap();
    println!("{:#?}", proposals.visuals);
    assert!(!proposals.visuals.is_empty());
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn transitions_are_validated_spaced_and_checked() {
    let t = |start: f64, kind: &str| json!({"start": start, "kind": kind, "duration": 9, "audio": "keep", "reason": "r"});
    let value = json!({"reply": "ok", "transitions": [
        t(0.0, "fade_in"), t(3.0, "wipe"), t(20.0, "dissolve"), t(40.0, "dissolve"),
        t(60.0, "dissolve"), t(80.0, "spiral"), t(500.0, "cut"), t(99.9, "slide"),
    ]});
    let mut proposals = TransitionProposals::default();
    add_transitions(&mut proposals, value, 100.0, &[20.5, 40.0]).unwrap();
    let starts: Vec<f64> = proposals.transitions.iter().map(|t| t.start).collect();
    assert_eq!(starts, [0.0, 20.0, 40.0, 60.0]);
    assert_eq!(proposals.rejected, 4);
    assert!(proposals.transitions.iter().all(|t| t.duration == 2.0));
    assert!(proposals.transitions[1].warnings.is_empty());
    let last = proposals.transitions[3].warnings.join(" ");
    assert!(
        last.contains("Aucune rupture") && last.contains("répété"),
        "{last}"
    );
}

/// Vrai appel, avec un texte inventé.
#[test]
#[ignore]
fn real_claude_proposes_transitions() {
    let base = sandbox("transitions");
    let lines = [
        Line {
            start: 0.0,
            end: 14.0,
            text: "Bonjour, nous allons voir comment lister des fichiers.".into(),
        },
        Line {
            start: 15.0,
            end: 30.0,
            text: "Deuxième chapitre : maintenant, les droits d'accès.".into(),
        },
    ];
    let content = course_content("Le terminal", "", 30.0, &lines, &[(14.0, 15.0)]);
    let prompt = transitions_prompt(&content, "", &[14.5], "", "");
    let Outcome::Done(value) =
        ask(&find().unwrap(), &base, &prompt, TRANSITIONS_SCHEMA, |_| {}).unwrap()
    else {
        panic!("pas de réponse");
    };
    let mut proposals = TransitionProposals::default();
    add_transitions(&mut proposals, value, 30.0, &[14.5]).unwrap();
    println!("{:#?}", proposals.transitions);
    assert!(!proposals.transitions.is_empty());
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn automatic_edit_fills_every_list() {
    let base = sandbox("auto");
    let schema: serde_json::Value = serde_json::from_str(&super::auto::schema()).unwrap();
    for name in ["reply", "cuts", "titles", "visuals", "transitions"] {
        assert!(schema["properties"][name].is_object(), "{name}");
    }
    let value = json!({"reply": "ok",
        "cuts": [{"start": 2.0, "end": 3.0, "reason": "r", "confidence": 0.9, "impact": ""}],
        "titles": [{"start": 0.0, "duration": 4, "text": "Introduction"}],
        "visuals": [visual(5.0, "Étapes", "Un", "un deux")],
        "transitions": [{"start": 0.0, "kind": "fade_in", "duration": 0.6, "audio": "fade", "reason": "r"}]});
    super::auto::store(&base, "v.mp4", value, 20.0, "un deux", &[]).unwrap();
    assert_eq!(conversation(&base, "v.mp4").turns[0].cuts.len(), 1);
    assert_eq!(load_visuals(&base, "v.mp4").visuals.len(), 1);
    assert_eq!(
        super::transitions::load_transitions(&base, "v.mp4")
            .transitions
            .len(),
        1
    );
    std::fs::remove_dir_all(base).unwrap();
}

/// Vrai appel, avec un texte inventé.
#[test]
#[ignore]
fn real_claude_edits_everything() {
    let base = sandbox("auto-real");
    let lines = [
        Line { start: 0.0, end: 6.0, text: "Bonjour, aujourd'hui on va, euh, non je recommence.".into() },
        Line { start: 8.0, end: 20.0, text: "Bonjour, aujourd'hui trois étapes pour publier un site : écrire, tester, mettre en ligne.".into() },
        Line { start: 21.0, end: 32.0, text: "Deuxième partie : comment tester avant de publier.".into() },
    ];
    let content = course_content("Publier un site", "", 33.0, &lines, &[(6.0, 8.0)]);
    let Outcome::Done(value) = ask(
        &find().unwrap(),
        &base,
        &super::auto::prompt(&content, "", &[]),
        &super::auto::schema(),
        |_| {},
    )
    .unwrap() else {
        panic!("pas de réponse");
    };
    println!("{value:#}");
    super::auto::store(&base, "v.mp4", value, 33.0, &content, &[]).unwrap();
    assert!(!conversation(&base, "v.mp4").turns[0].cuts.is_empty());
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn fades_near_an_edge_are_moved_to_it() {
    let t = |start: f64, kind: &str| json!({"start": start, "kind": kind, "duration": 1, "audio": "fade", "reason": "r"});
    let value = json!({"reply": "", "transitions": [t(0.5, "fade_in"), t(32.0, "fade_out")]});
    let mut proposals = TransitionProposals::default();
    add_transitions(&mut proposals, value, 33.0, &[]).unwrap();
    let starts: Vec<f64> = proposals.transitions.iter().map(|t| t.start).collect();
    assert_eq!(starts, [0.0, 33.0]);
}

/// Vrai appel, avec un texte inventé.
#[test]
#[ignore]
fn real_claude_edits_dynamically() {
    let base = sandbox("dynamic-real");
    let text = "Salut à tous. Aujourd'hui eux on va, non je reprends. Aujourd'hui trois erreurs qui ruinent vos mots de passe. La première, les réutiliser partout.";
    let words: Vec<Line> = text
        .split_whitespace()
        .enumerate()
        .map(|(i, w)| Line {
            start: i as f64 * 0.4,
            end: i as f64 * 0.4 + 0.35,
            text: w.into(),
        })
        .collect();
    let lines = [Line {
        start: 0.0,
        end: 9.6,
        text: text.into(),
    }];
    let content = course_content("Mots de passe", "", 10.0, &lines, &[]);
    let Outcome::Done(value) = ask(
        &find().unwrap(),
        &base,
        &dynamic_prompt(&content, &words, ""),
        DYNAMIC_SCHEMA,
        |_| {},
    )
    .unwrap() else {
        panic!("pas de réponse");
    };
    println!("{value:#}");
    store_dynamic(&base, "v.mp4", value, 10.0, &[(1.0, 1.4, "Blanc")]).unwrap();
    assert!(conversation(&base, "v.mp4").turns[0].cuts.len() >= 2);
    assert!(!load_zooms(&base, "v.mp4").is_empty());
    std::fs::remove_dir_all(base).unwrap();
}
