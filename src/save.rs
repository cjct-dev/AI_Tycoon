use frontier_lab::{catalog::*, sim::Game};
use serde::{Deserialize, Serialize};
pub mod slots;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

pub fn location() -> Result<PathBuf, String> {
    if let Some(d) = env::var_os("FRONTIER_LAB_HOME").filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(d).join("lab.json"));
    }
    let home = || env::home_dir().filter(|d| d.is_absolute());
    let absolute = |key| {
        env::var_os(key)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    let base = if cfg!(target_os = "windows") {
        absolute("APPDATA").or_else(home)
    } else if cfg!(target_os = "macos") {
        home().map(|h| h.join("Library/Application Support"))
    } else {
        absolute("XDG_DATA_HOME").or_else(|| home().map(|h| h.join(".local/share")))
    };
    base.map(|b| b.join("FrontierLab/lab.json")).ok_or_else(|| {
        "Could not locate your home directory. Set FRONTIER_LAB_HOME to a writable folder.".into()
    })
}
/// Keep a separate handle open for the session. Renaming a save for an
/// atomic update would invalidate a lock held on the save itself. A crash
/// releases this OS lock. The empty file can safely remain in place.
pub fn lock(base: &Path) -> Result<fs::File, String> {
    let path = base.with_file_name(".frontier-lab.lock");
    let file = (|| {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&path)
    })()
    .map_err(|e| format!("Could not open your save folder. {} ({e})", path.display()))?;
    file.try_lock().map_err(|e| match e {
        fs::TryLockError::WouldBlock => {
            "Frontier Lab is already open with these saves. Close the other window first."
                .to_owned()
        }
        fs::TryLockError::Error(reason) => {
            format!("Could not lock your saves at {}. {reason}", path.display())
        }
    })?;
    Ok(file)
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "The save data is inconsistent")
}
/// The first eight job IDs and nine technologies retain their original meanings.
/// A completed original campaign resumes with its company and unlocks intact.
fn upgrade(document: &mut serde_json::Value) -> io::Result<()> {
    for (name, old, new, pad) in [
        ("tech", 9, TECH.len(), serde_json::json!(false)),
        ("shipped", 8, BRIEFS.len(), serde_json::json!(0)),
        ("best", 8, BRIEFS.len(), serde_json::json!(0)),
    ] {
        let field = document
            .get_mut(name)
            .and_then(|v| v.as_array_mut())
            .ok_or_else(invalid)?;
        if field.len() != old {
            return Err(invalid());
        }
        field.resize(new, pad)
    }
    document["version"] = 2.into();
    document["won"] = false.into();
    document["tutorial"] = 2.into();
    for name in ["cycle", "deadline", "reliable_days", "wins"] {
        document[name] = 0.into()
    }
    Ok(())
}
fn decode(bytes: &[u8]) -> io::Result<Game> {
    use frontier_lab::sim::Plan;
    let mut document: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| invalid())?;
    let legacy = match document.get("version").and_then(|v| v.as_u64()) {
        Some(1) => {
            upgrade(&mut document)?;
            true
        }
        Some(2..=4) => false,
        Some(n) if n > 4 => {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "A newer version of Frontier Lab created this save.",
            ));
        }
        _ => return Err(invalid()),
    };
    if document.get("version").and_then(|v| v.as_u64()) == Some(2)
        && let Some(old) = document
            .pointer_mut("/assignments/courses")
            .and_then(|v| v.as_array_mut())
        && old.len() == FOUNDERS
    {
        old.resize(NAMES.len(), serde_json::json!(0));
    }
    let mut g: Game = serde_json::from_value(document).map_err(|_| invalid())?;
    let prior_crew = g.version < 3;
    if prior_crew {
        g.migrate_machines();
        g.migrate_inference();
        for p in &mut g.team {
            p.migrate_salary();
        }
    }
    if g.version < 4 {
        g.papers.original_schedule = true;
    }
    g.version = 4;
    let design_valid = |kind, arch| {
        kind < BRIEFS.len()
            && arch
                < (Plan {
                    kind,
                    ..Plan::default()
                })
                .architectures()
                .len()
    };
    if g.tutorial > 3
        || !g.company.valid(g.day)
        || !(1..=100_000_000).contains(&g.day)
        || !(0..=100).contains(&g.rep)
        || !(0..=10_000_000).contains(&g.cycle)
        || !(0..=g.cycle).contains(&g.wins)
        || !(0..=60).contains(&g.reliable_days)
        || !(0..=1_000_000).contains(&g.debt)
        || g.cash < -1_000_000
        || !(0..=100_000_000).contains(&g.science)
        || !(0..=100_000_060).contains(&g.next_event)
        || !(0..=100_000_060).contains(&g.deadline)
        || !(0..=6).contains(&g.throttle)
        || !(0..=6).contains(&g.tired)
        || g.shipped.iter().any(|&n| !(0..=100_000_000).contains(&n))
        || g.best.iter().any(|&v| !(0..=99).contains(&v))
        || g.records.len() > 40
        || g.records.iter().any(|&(kind, score, _, pay)| {
            kind >= BRIEFS.len() || !(1..=99).contains(&score) || pay < 0
        })
        || g.history.len() > 60
        || g.log.len() > 50
        || g.log.iter().any(|line| line.len() > 512)
        || g.office >= OFFICES.len()
        || g.built() > g.space()
        || !g.valid_infrastructure()
        || !g.valid_reputation()
        || !g.valid_layout()
        || !g.market.valid()
        || !g.library.valid(&g)
        || g.team.is_empty()
        || g.team.len() > DESKS[g.office]
        || g.team.iter().enumerate().any(|(i, p)| {
            p.name >= NAMES.len()
                || p.role >= ROLES.len()
                || (i == 0) != (p.role == 0)
                || i == 0 && p.name >= FOUNDERS
                || !(1..=4).contains(&p.level)
                || !(0..=5).contains(&p.course)
                || !p.valid_career()
                || g.team[..i].iter().any(|other| other.name == p.name)
        })
        || g.streaks
            .iter()
            .any(|&n| n > frontier_lab::benchmarks::STREAK)
        || !g.valid_alumni()
        || !g.assignments_valid()
        || g.event.is_some_and(|e| e >= INCIDENTS.len())
        || g.pending_event.is_some_and(|e| e >= INCIDENTS.len())
        || g.apis.len() > frontier_lab::serving::API_LIMIT
        || !g.valid_inference()
        || g.apis.iter().any(|a| {
            !design_valid(a.kind, a.arch)
                || a.price > 2
                || !(0..=200_000_000).contains(&a.age)
                || !(-3..=99).contains(&a.score)
        })
        || !g.valid_papers()
        || g.jobs().any(|r| {
            !design_valid(r.plan.kind, r.plan.arch)
                || !(1..=100_010_000).contains(&r.due)
                || r.plan.recipe >= r.plan.recipes().len()
                || r.stage >= r.brief().phases.len()
                || r.round >= r.rounds()
                || r.revisions.len() > r.rounds()
                || r.decision && r.phase() != 5
                || r.post_review && !(r.phase() == 3 && r.stage > 1)
                || r.audit && r.phase() < 5
                || !(0..=39).contains(&r.discount)
                || !(0..=99).contains(&r.assurance)
                || !(0..=50_000_000).contains(&r.spent)
                || !(-1000..=1000).contains(&r.quality)
                || !(0.0..=1e6).contains(&r.done)
                || r.loss.len() > 100_000
                || r.loss
                    .iter()
                    .any(|&(a, b)| !(0.0..=2.0).contains(&a) || !(0.0..=2.0).contains(&b))
        })
    {
        return Err(invalid());
    }
    if prior_crew {
        g.migrate_crew();
    }
    if !g.valid_rosters() || !g.valid_development() {
        return Err(invalid());
    }
    if legacy {
        for i in 0..8 {
            g.cleared[i] = g.passed(i)
        }
        if let Some(r) = g.run.as_mut() {
            r.spent = r.plan.cost() + if r.audit { r.audit_cost() } else { 0 };
        }
        for i in 0..8 {
            if g.passed(i) && g.shipped[i] > 0 {
                g.library.remember(frontier_lab::community::Version {
                    kind: i,
                    number: g.shipped[i],
                    day: g.day,
                    score: g.best[i],
                    student: false,
                    assurance: 0,
                    arch: 0,
                });
            }
        }
        g.note("New research paths available. Your original lab has been carried forward.");
    }
    g.publications.resize(g.records.len(), false);
    g.reports.resize(g.records.len(), false);
    // Earlier saves could be made just after a publication while a
    // different run was still showing yesterday's review price.
    g.refresh_review_discounts();
    Ok(g)
}

fn document(path: &Path) -> io::Result<Vec<u8>> {
    if fs::metadata(path)?.len() > 8 * 1024 * 1024 {
        return Err(invalid());
    }
    fs::read(path)
}
pub fn read(path: &Path) -> io::Result<Game> {
    decode(&document(path)?)
}
fn load(path: &Path) -> io::Result<crate::App> {
    let source = document(path)?;
    let mut app = crate::App::new(decode(&source)?);
    app.files.source = Some(source);
    Ok(app)
}
/// Preserve an unreadable document before creating a fresh lab. A newer
/// save format or an IO failure needs the player's attention and stays put.
pub fn resume(path: &Path) -> Result<crate::App, String> {
    use crate::{App, fresh_lab};
    match load(path) {
        Ok(a) => Ok(a),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(App::new(fresh_lab())),
        Err(e) if e.kind() == io::ErrorKind::InvalidData => {
            let backup = path.with_extension(format!("{}.bak", stamp()));
            fs::rename(path, &backup)
                .map_err(|err| format!("Could not safely back up {}. {err}", path.display()))?;
            let mut a = App::new(fresh_lab());
            a.tell("Unreadable save backed up. Starting fresh.");
            Ok(a)
        }
        Err(e) => Err(format!(
            "Your save is intact, but it couldn't be opened. {} ({e})",
            path.display()
        )),
    }
}

fn stamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}

/// Exclusive creation protects a newly occupied slot and temporary files
/// alike. Only clean up a file after this process successfully created it.
fn create(path: &Path, data: &[u8]) -> io::Result<()> {
    use io::Write;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut fresh = fs::File::create_new(path)?;
    if let Err(error) = fresh.write_all(data).and_then(|_| fresh.sync_all()) {
        drop(fresh);
        let _ = fs::remove_file(path);
        return Err(error);
    }
    Ok(())
}

fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temp = path.with_extension(format!("{}-{}.tmp", std::process::id(), stamp()));
    create(&temp, bytes)?;
    let result = fs::rename(&temp, path);
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
/// This file belongs to the player. Replacing the current company must never
/// erase solved Academy challenges or reset the desktop controls.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Preferences {
    active: usize,
    sound: bool,
    fullscreen: bool,
    reduced_motion: bool,
    badges: Vec<u8>,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            active: 0,
            sound: true,
            fullscreen: true,
            reduced_motion: false,
            badges: Vec::new(),
        }
    }
}
impl Preferences {
    pub fn active(&self) -> usize {
        if self.active < slots::COUNT {
            self.active
        } else {
            0
        }
    }
    pub fn read(path: &Path) -> io::Result<Self> {
        match fs::metadata(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
            Ok(meta) if meta.len() > 65536 => Err(invalid()),
            Ok(_) => serde_json::from_slice(&fs::read(path)?).map_err(|_| invalid()),
        }
    }
    pub fn apply(&self, app: &mut crate::App) {
        app.files.active = self.active();
        app.sound = self.sound;
        app.screen = self.fullscreen;
        app.reduced_motion = self.reduced_motion;
        app.lesson.restore_badges(&self.badges);
    }
    pub fn capture(app: &crate::App) -> Self {
        Self {
            active: app.files.active,
            sound: app.sound,
            fullscreen: app.screen,
            reduced_motion: app.reduced_motion,
            badges: app.lesson.badges().to_vec(),
        }
    }
    /// Keep the player's choice even when this device had to fall back to
    /// windowed mode. Only allocate a new settings snapshot after a change.
    pub fn changes(&self, app: &crate::App, fullscreen: bool) -> Option<Self> {
        if self.active == app.files.active
            && self.sound == app.sound
            && self.fullscreen == fullscreen
            && self.reduced_motion == app.reduced_motion
            && self.badges == app.lesson.badges()
        {
            None
        } else {
            Some(Self {
                fullscreen,
                ..Self::capture(app)
            })
        }
    }
    pub fn write(&self, path: &Path) -> io::Result<()> {
        replace(path, &serde_json::to_vec(self)?)
    }
}
#[cfg(test)]
mod tests;
