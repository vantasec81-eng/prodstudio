//! Transitions qui ne changent pas la durée : un calque recouvre la vidéo autour d'un instant. Les
//! sous-titres, titres et visuels restent donc synchrones, et la voix n'est jamais chevauchée.
use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

use super::compose::{fail, tool};
use crate::errors::AppError;

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Cut,
    FadeIn,
    FadeOut,
    Dissolve,
    Slide,
    ZoomIn,
    ZoomOut,
    Wipe,
}

impl Kind {
    /// Ces effets font partir la dernière image du plan précédent.
    pub fn needs_still(self) -> bool {
        !matches!(self, Kind::Cut | Kind::FadeIn | Kind::FadeOut)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Audio {
    /// La voix n'est pas touchée.
    #[default]
    Keep,
    /// Fondu à la sortie puis à l'entrée, sans chevauchement.
    Fade,
    /// Volume abaissé de moitié au passage.
    Duck,
}

#[derive(Debug, Clone, Copy)]
pub struct Transition {
    pub kind: Kind,
    /// Instant dans la vidéo montée.
    pub at: f64,
    pub duration: f64,
    pub audio: Audio,
}

impl Transition {
    /// Passage de la vidéo recouvert par le calque.
    fn window(&self) -> (f64, f64) {
        match self.kind {
            Kind::FadeOut => (self.at - self.duration, self.at),
            _ => (self.at, self.at + self.duration),
        }
    }
}

/// Transitions à appliquer, dans l'ordre et bornées à la vidéo ; les coupes franches ne demandent rien.
pub fn plan(list: &[Transition], total: f64) -> Result<Vec<Transition>, AppError> {
    let mut planned: Vec<Transition> = list
        .iter()
        .copied()
        .filter(|t| t.kind != Kind::Cut)
        .collect();
    planned.sort_by(|a, b| a.at.total_cmp(&b.at));
    for t in &mut planned {
        if !(t.at.is_finite() && (0.2..=2.0).contains(&t.duration)) {
            return Err(AppError::Invalid(
                "une transition dure de 0,2 à 2 secondes".into(),
            ));
        }
        let room = match t.kind {
            Kind::FadeOut => t.at.min(total),
            _ => total - t.at,
        };
        if t.kind.needs_still() && t.at < 0.1 {
            return Err(AppError::Invalid(
                "au tout début, seul un fondu à l'ouverture est possible".into(),
            ));
        }
        if room < 0.2 || t.at < 0.0 {
            return Err(AppError::Invalid(format!(
                "pas assez de vidéo pour la transition à {:.1} s",
                t.at
            )));
        }
        t.duration = t.duration.min(room);
        t.at = t.at.min(total);
    }
    let mut end = 0.0_f64;
    for t in &planned {
        let (from, to) = t.window();
        if from < end - 0.001 {
            return Err(AppError::Invalid(format!(
                "deux transitions se chevauchent vers {:.1} s",
                t.at
            )));
        }
        end = to;
    }
    Ok(planned)
}

/// Chaîne de filtres du calque `name`. `still` : entrée FFmpeg de l'image du plan précédent.
pub fn layer(t: &Transition, still: Option<usize>, size: (u32, u32), name: &str) -> String {
    let d = t.duration;
    let (from, _) = t.window();
    let (width, height) = size;
    let source = match still {
        Some(input) => format!("[{input}:v]format=rgba"),
        None => format!("color=c=black:s={width}x{height}:r=30:d={d:.3},format=rgba"),
    };
    let out = format!("fade=t=out:st=0:d={d:.3}:alpha=1");
    let effect = match t.kind {
        Kind::FadeOut => format!("fade=t=in:st=0:d={d:.3}:alpha=1"),
        Kind::ZoomIn | Kind::ZoomOut => {
            let sign = if t.kind == Kind::ZoomIn { '+' } else { '-' };
            format!("{out},scale=w='trunc(iw*(1{sign}0.15*min(t/{d:.3},1))/2)*2':h=-2:eval=frame")
        }
        // La frontière avance de gauche à droite et découvre le plan suivant.
        Kind::Wipe => {
            format!("geq=r='r(X,Y)':g='g(X,Y)':b='b(X,Y)':a='if(lt(X,W*T/{d:.3}),0,255)'")
        }
        Kind::Slide => "null".into(),
        _ => out,
    };
    format!("{source},{effect},setpts=PTS+{from:.3}/TB[{name}]")
}

pub fn placement(t: &Transition) -> String {
    let position = match t.kind {
        Kind::Slide => format!(
            "x='-main_w*clip((t-{:.3})/{:.3},0,1)':y=0",
            t.at, t.duration
        ),
        Kind::ZoomIn | Kind::ZoomOut => "x=(main_w-overlay_w)/2:y=(main_h-overlay_h)/2".into(),
        _ => "x=0:y=0".into(),
    };
    format!("{position}:eval=frame:eof_action=pass")
}

/// Filtres de volume ; chaîne vide si la voix reste telle quelle.
pub fn audio_filters(list: &[Transition]) -> String {
    list.iter()
        .filter(|t| t.audio != Audio::Keep)
        .map(|t| {
            let at = t.at;
            // Rampe courte : la voix ne doit pas disparaître longtemps.
            let ramp = (t.duration / 2.0).min(0.3);
            let gain = match (t.audio, t.kind) {
                (Audio::Duck, _) => format!("1-0.5*max(0,1-abs(t-{at:.3})/{ramp:.3})"),
                (_, Kind::FadeIn) => format!("if(gte(t,{at:.3}),min(1,(t-{at:.3})/{ramp:.3}),1)"),
                (_, Kind::FadeOut) => format!("if(lt(t,{at:.3}),min(1,({at:.3}-t)/{ramp:.3}),1)"),
                _ => format!("min(1,abs(t-{at:.3})/{ramp:.3})"),
            };
            format!("volume='{gain}':eval=frame")
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// Ruptures visuelles (changement d'écran), en secondes de la source. La vidéo n'est que lue.
pub fn scene_changes(video: &Path) -> Result<Vec<f64>, AppError> {
    let output = Command::new(tool("ffmpeg")?)
        .args(["-hide_banner", "-nostdin", "-i"])
        .arg(video)
        .args(["-an", "-vf", "scale=320:-2,select='gt(scene,0.2)',showinfo"])
        .args(["-f", "null", "-"])
        .output()?;
    if !output.status.success() {
        return Err(fail("analyse des scènes impossible"));
    }
    Ok(String::from_utf8_lossy(&output.stderr)
        .lines()
        .filter_map(|line| line.split_once("pts_time:")?.1.split_whitespace().next())
        .filter_map(|value| value.parse().ok())
        .collect())
}
