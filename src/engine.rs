//! Een taak draait op één werker. De enige langlevende tussenstand bij een
//! formaatkeuze bestaat uit formaataanduidingen en reeds gecontroleerde paden.
mod adapter;
mod media;
mod selection;

use crate::{process, storage};
use serde::{Deserialize, Serialize};
use std::{
    fmt,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use selection::{Plan, decide};

#[derive(Clone, Debug)]
pub struct Tools {
    pub ytdlp: PathBuf,
    pub dir: PathBuf,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Video,
    M4a,
    Mp3,
    Original,
}

#[derive(Debug)]
pub enum Event {
    Info {
        title: String,
        source: String,
        duration: Option<f64>,
        thumbnail: Option<String>,
    },
    Stage(String),
    Progress {
        bytes: u64,
        total: Option<u64>,
        speed: Option<f64>,
        eta: Option<f64>,
    },
}

#[derive(Debug)]
pub enum Outcome {
    Ready {
        path: PathBuf,
        width: u32,
        height: u32,
        silent: bool,
    },
    Choose(Vec<Choice>),
}

#[derive(Debug, Clone)]
pub struct Choice {
    pub label: String,
    plan: Box<Plan>,
}

impl fmt::Display for Choice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.label)
    }
}

struct Job<'a> {
    tools: &'a Tools,
    work: &'a Path,
    url: &'a str,
    stop: &'a AtomicBool,
    event: &'a mut dyn FnMut(Event),
    missing_duration: Option<(String, String)>,
}

impl Job<'_> {
    fn stage(&mut self, stage: &str) {
        (self.event)(Event::Stage(stage.to_owned()));
    }

    fn check(&self) -> Result<(), String> {
        if self.stop.load(Ordering::Acquire) {
            return Err("Geannuleerd.".into());
        }
        Ok(())
    }
}

const NO_AUDIO: &str = "Deze bron heeft geen geluid.";
const LOST_AUDIO: &str = "De verwachte audiotrack ontbreekt. Probeer een ander formaat.";
const BAD_MEDIA: &str =
    "Geen geldig mediabestand ontvangen. Controleer de link en probeer opnieuw.";
const INCOMPATIBLE: &str = "Het mediabestand heeft een ongeschikt formaat. Kies een andere bron.";

#[allow(clippy::too_many_arguments)]
pub fn run(
    tools: &Tools,
    work: &Path,
    url: &str,
    mode: Mode,
    limit: Option<u32>,
    choice: Option<Choice>,
    stop: &AtomicBool,
    event: &mut dyn FnMut(Event),
) -> Result<Outcome, String> {
    let mut job = Job {
        tools,
        work,
        url,
        stop,
        event,
        missing_duration: None,
    };
    job.check()?;
    if !tools.ytdlp.is_absolute() || !tools.dir.is_absolute() || !work.is_absolute() {
        return Err("De paden naar de hulpmiddelen of werkmap zijn ongeldig.".into());
    }
    let mut plan = match choice {
        Some(choice) => *choice.plan,
        None => {
            job.stage("Informatie ophalen");
            let info = job.inspect()?;
            let details = selection::details(&info, url);
            if let Event::Info {
                title,
                source,
                duration: None,
                ..
            } = &details
            {
                job.missing_duration = Some((title.clone(), source.clone()));
            }
            (job.event)(details);
            let (plan, ask) = decide(&info, mode, limit)?;
            if ask {
                return Ok(plan.options());
            }
            plan
        }
    };
    let needed = plan
        .streams()
        .filter(|s| s.path.is_none())
        .fold(0_u64, |sum, s| sum.saturating_add(s.size));
    if needed > 0 {
        storage::space(work, needed.saturating_mul(2))?;
    }
    job.acquire(&mut plan.main, mode != Mode::Video)?;
    if let Some(ref mut stream) = plan.audio {
        job.acquire(stream, true)?;
    }
    job.finish(plan, mode)
}
