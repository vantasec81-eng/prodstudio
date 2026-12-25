//! Sous-titres : découpage du texte, report sur la vidéo montée, format SRT.
use serde::Serialize;

use super::edit::output_range;
use super::transcribe::Line;

/// Deux lignes d'environ 42 caractères.
const MAX_CHARS: usize = 84;

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Cue {
    pub start: f64,
    pub end: f64,
    pub text: String,
    /// Mot mis en évidence (sous-titres animés).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<usize>,
}

fn chunks(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match found.last_mut() {
            Some(last) if last.chars().count() + 1 + word.chars().count() <= MAX_CHARS => {
                last.push(' ');
                last.push_str(word);
            }
            _ => found.push(word.into()),
        }
    }
    found
}

/// Sous-titres de la vidéo montée. Une phrase longue est découpée, son temps réparti selon le
/// nombre de caractères ; ce qui est entièrement coupé disparaît.
pub fn cues(lines: &[Line], kept: &[(f64, f64)]) -> Vec<Cue> {
    let mut cues: Vec<Cue> = Vec::new();
    for line in lines {
        let parts = chunks(&line.text);
        let total: usize = parts.iter().map(|p| p.chars().count()).sum();
        let mut start = line.start;
        for text in parts {
            let share = (line.end - line.start) * text.chars().count() as f64 / total as f64;
            if let Some((from, to)) = output_range(kept, start, share) {
                // Jamais deux sous-titres à la fois.
                let from = cues.last().map_or(from, |c| from.max(c.end));
                if to - from >= 0.1 {
                    cues.push(Cue {
                        start: from,
                        end: to,
                        text,
                        active: None,
                    });
                }
            }
            start += share;
        }
    }
    cues
}

fn timestamp(seconds: f64) -> String {
    let ms = (seconds.max(0.0) * 1000.0).round() as u64;
    format!(
        "{:02}:{:02}:{:02},{:03}",
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}

pub fn srt(cues: &[Cue]) -> String {
    cues.iter()
        .enumerate()
        .map(|(i, c)| {
            format!(
                "{}\n{} --> {}\n{}\n\n",
                i + 1,
                timestamp(c.start),
                timestamp(c.end),
                c.text
            )
        })
        .collect()
}

/// Liste lue par FFmpeg : `0.png` (vide) entre les sous-titres, `N.png` pour le N-ième.
pub fn concat_list(cues: &[Cue]) -> String {
    let mut list = String::from("ffconcat version 1.0\n");
    let mut time = 0.0;
    for (i, cue) in cues.iter().enumerate() {
        if cue.start - time > 0.001 {
            list += &format!("file 0.png\nduration {:.3}\n", cue.start - time);
        }
        list += &format!("file {}.png\nduration {:.3}\n", i + 1, cue.end - cue.start);
        time = cue.end;
    }
    list += "file 0.png\nduration 1\nfile 0.png\n";
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(start: f64, end: f64, text: &str) -> Line {
        Line {
            start,
            end,
            text: text.into(),
        }
    }

    #[test]
    fn follows_the_cuts_and_formats_srt() {
        let lines = [
            line(0.0, 2.0, "Bonjour"),
            line(3.0, 4.0, "coupé"),
            line(6.0, 8.0, "Suite"),
        ];
        let found = cues(&lines, &[(0.0, 2.5), (5.0, 10.0)]);
        assert_eq!(found.len(), 2);
        assert_eq!((found[1].start, found[1].end), (3.5, 5.5));
        assert_eq!(
            srt(&found[1..]),
            "1\n00:00:03,500 --> 00:00:05,500\nSuite\n\n"
        );
        assert!(concat_list(&found).contains("file 0.png\nduration 1.500\nfile 2.png"));
    }

    #[test]
    fn splits_long_sentences() {
        let text = "mot ".repeat(60);
        let found = cues(&[line(0.0, 12.0, &text)], &[(0.0, 12.0)]);
        assert!(found.len() == 3 && found.iter().all(|c| c.text.len() <= MAX_CHARS));
        assert!((found[2].end - 12.0).abs() < 0.001);
    }
}
