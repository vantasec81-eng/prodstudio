//! Style « Dynamique » : recadrage vertical, zooms sur le visage, coupes serrées et sous-titres mot à
//! mot. Tout est calculé ici ; la source n'est que lue.
use serde::{Deserialize, Serialize};

use super::subtitles::Cue;
use super::transcribe::Line;

pub const VERTICAL: (u32, u32) = (1080, 1920);

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Default)]
pub struct Look {
    /// Sortie 9:16.
    pub vertical: bool,
    /// Zooms qui alternent d'un plan à l'autre, et sur les phrases fortes.
    pub punch: bool,
    /// Position horizontale du cadrage vertical : 0 à gauche, 1 à droite.
    pub focus: f64,
}

/// Morceau d'image à monter, avec son grossissement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shot {
    pub start: f64,
    pub end: f64,
    pub zoom: f64,
}

/// Découpe l'image des passages gardés ; le son, lui, n'est pas redécoupé.
pub fn shots(kept: &[(f64, f64)], strong: &[(f64, f64)], punch: bool) -> Vec<Shot> {
    let mut shots = Vec::new();
    for (i, &(start, end)) in kept.iter().enumerate() {
        let base = if punch && i % 2 == 1 { 1.12 } else { 1.0 };
        let mut edges = vec![start, end];
        if punch {
            for &(a, b) in strong {
                edges.extend(
                    [a, b]
                        .into_iter()
                        .filter(|&t| t > start + 0.2 && t < end - 0.2),
                );
            }
        }
        edges.sort_by(f64::total_cmp);
        edges.dedup_by(|a, b| (*a - *b).abs() < 0.1);
        for pair in edges.windows(2) {
            let middle = (pair[0] + pair[1]) / 2.0;
            let zoom = if punch && strong.iter().any(|&(a, b)| (a..b).contains(&middle)) {
                1.25
            } else {
                base
            };
            shots.push(Shot {
                start: pair[0],
                end: pair[1],
                zoom,
            });
        }
    }
    shots
}

/// Filtres de cadrage d'un plan vers `size` ; vide si l'image reste telle quelle.
pub fn framing(look: &Look, zoom: f64, size: (u32, u32)) -> String {
    if !look.vertical && !look.punch {
        return String::new();
    }
    let mut filters = String::new();
    if look.vertical {
        let focus = look.focus.clamp(0.0, 1.0);
        filters += &format!(
            ",crop=w='min(iw,ih*9/16)':h='min(ih,iw*16/9)':x='(iw-ow)*{focus:.3}':y='(ih-oh)/2'"
        );
    }
    if zoom > 1.0 {
        // Un peu au-dessus du centre : c'est là qu'est le visage.
        filters += &format!(",crop=w=iw/{zoom}:h=ih/{zoom}:x='(iw-ow)/2':y='(ih-oh)*0.35'");
    }
    format!("{filters},scale={}:{},setsar=1", size.0, size.1)
}

const FILLERS: [&str; 7] = ["euh", "heu", "euhm", "hum", "hmm", "mmh", "beuh"];

fn is_filler(word: &str) -> bool {
    let word: String = word
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect();
    FILLERS.contains(&word.as_str())
}

/// Coupes sûres, sans avis de Claude : blancs et « euh ». Un peu d'air reste autour de la parole.
pub fn tight_cuts(silences: &[(f64, f64)], words: &[Line]) -> Vec<(f64, f64, &'static str)> {
    let blanks = silences
        .iter()
        .map(|&(a, b)| (a + 0.1, b - 0.12, "Blanc"))
        .filter(|(a, b, _)| b - a >= 0.2);
    let fillers = words
        .iter()
        .filter(|w| is_filler(&w.text) && w.end - w.start >= 0.1)
        .map(|w| (w.start, w.end, "Hésitation"));
    blanks.chain(fillers).collect()
}

/// Whisper fait commencer un mot au début du silence qui le précède : on le ramène à la parole.
pub fn trim_to_speech(words: &mut [Line], silences: &[(f64, f64)]) {
    for word in words {
        for &(from, to) in silences {
            if word.start >= from - 0.2 && word.start < to && word.end > to {
                word.start = (to - 0.05).max(word.start);
            }
        }
    }
}

/// Mots des phrases corrigées par l'utilisateur, avec les instants de la reconnaissance mot à mot
/// quand leur nombre correspond ; sinon répartis selon leur longueur.
pub fn caption_words(lines: &[Line], words: &[Line]) -> Vec<Line> {
    let mut result = Vec::new();
    for line in lines {
        let texts: Vec<&str> = line.text.split_whitespace().collect();
        let timed: Vec<&Line> = words
            .iter()
            .filter(|w| {
                let middle = (w.start + w.end) / 2.0;
                middle >= line.start && middle < line.end
            })
            .collect();
        let letters: usize = texts.iter().map(|t| t.chars().count()).sum();
        let mut at = line.start;
        for (i, text) in texts.iter().enumerate() {
            let (start, end) = if timed.len() == texts.len() {
                (timed[i].start, timed[i].end)
            } else {
                let share = text.chars().count() as f64 / letters as f64;
                let start = at;
                at += (line.end - line.start) * share;
                (start, at)
            };
            result.push(Line {
                start,
                end,
                text: (*text).to_string(),
            });
        }
    }
    result
}

/// Sous-titres par groupes de trois mots au plus, une image par mot mis en évidence. `words` sont
/// en temps de la source ; le résultat est en temps de la vidéo montée.
pub fn captions(words: &[Line], kept: &[(f64, f64)]) -> Vec<Cue> {
    let mut spoken: Vec<(f64, f64, &str)> = words
        .iter()
        .filter_map(|w| {
            let (from, to) = (
                super::edit::output_time(kept, w.start),
                super::edit::output_time(kept, w.end),
            );
            (to - from >= 0.05).then_some((from, to, w.text.as_str()))
        })
        .collect();
    spoken.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut groups: Vec<Vec<(f64, f64, &str)>> = Vec::new();
    for word in spoken {
        match groups.last_mut() {
            Some(group)
                if group.len() < 3
                    && word.0 - group[group.len() - 1].1 < 0.6
                    && !group[group.len() - 1].2.ends_with(['.', '!', '?']) =>
            {
                group.push(word)
            }
            _ => groups.push(vec![word]),
        }
    }
    let mut cues: Vec<Cue> = Vec::new();
    for (g, group) in groups.iter().enumerate() {
        let text = group.iter().map(|w| w.2).collect::<Vec<_>>().join(" ");
        let limit = groups.get(g + 1).map_or(f64::MAX, |next| next[0].0);
        for (i, word) in group.iter().enumerate() {
            let start = cues.last().map_or(word.0, |c| word.0.max(c.end));
            let end = group
                .get(i + 1)
                .map_or_else(|| (word.1 + 0.15).min(limit), |next| next.0);
            if end - start >= 0.03 {
                cues.push(Cue {
                    start,
                    end,
                    text: text.clone(),
                    active: Some(i),
                });
            }
        }
    }
    cues
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(start: f64, end: f64, text: &str) -> Line {
        Line {
            start,
            end,
            text: text.into(),
        }
    }

    #[test]
    fn zooms_alternate_and_stress_strong_phrases() {
        let cut = shots(&[(0.0, 2.0), (3.0, 9.0)], &[(5.0, 6.0)], true);
        let zooms: Vec<f64> = cut.iter().map(|s| s.zoom).collect();
        assert_eq!(zooms, [1.0, 1.12, 1.25, 1.12]);
        assert_eq!(shots(&[(0.0, 2.0)], &[(0.5, 1.0)], false).len(), 1);
    }

    #[test]
    fn cuts_blanks_and_hesitations() {
        let words = [word(1.0, 1.4, " Euh,"), word(2.0, 2.5, "heure")];
        let cuts = tight_cuts(&[(3.0, 4.0), (5.0, 5.3)], &words);
        assert_eq!(cuts.len(), 2);
        assert!((cuts[0].0 - 3.1).abs() < 0.001 && (cuts[0].1 - 3.88).abs() < 0.001);
        assert_eq!(cuts[1], (1.0, 1.4, "Hésitation"));
    }

    #[test]
    fn words_start_with_the_voice_not_the_silence() {
        let mut words = [word(1.0, 2.71, "Aujourd'hui"), word(3.0, 3.5, "on")];
        trim_to_speech(&mut words, &[(1.07, 2.5)]);
        assert!((words[0].start - 2.45).abs() < 0.001);
        assert_eq!(words[1].start, 3.0);
    }

    #[test]
    fn captions_follow_corrections_and_cuts() {
        let lines = [word(0.0, 4.0, "Bonjour à tous ici.")];
        // Même nombre de mots : instants repris ; le texte corrigé est gardé.
        let timed = [
            word(0.0, 0.5, "bonjour"),
            word(0.5, 0.7, "a"),
            word(0.7, 1.2, "tous"),
            word(3.0, 3.5, "ici"),
        ];
        let words = caption_words(&lines, &timed);
        assert_eq!((words[3].start, words[3].text.as_str()), (3.0, "ici."));
        let cues = captions(&words, &[(0.0, 1.2), (2.9, 4.0)]);
        assert_eq!(cues.len(), 4);
        assert_eq!(
            (cues[0].text.as_str(), cues[0].active),
            ("Bonjour à tous", Some(0))
        );
        assert_eq!(cues[3].text, "ici.");
        assert!(cues.windows(2).all(|p| p[0].end <= p[1].start + 0.001));
        // Nombre différent : les mots sont répartis dans la phrase.
        let spread = caption_words(&lines, &timed[..2]);
        assert!(spread.len() == 4 && (spread[3].end - 4.0).abs() < 0.001);
    }
}
