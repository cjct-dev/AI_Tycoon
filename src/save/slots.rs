//! The first save keeps its original filename. Each other lab gets a separate
//! file and RNG state. Switching companies is a save-before-load transaction.
use super::*;
use crate::App;

pub const COUNT: usize = 3;
const FILES: [&str; COUNT] = ["lab.json", "lab-2.json", "lab-3.json"];
pub fn file(base: &Path, id: usize) -> PathBuf {
    base.with_file_name(FILES[id])
}

#[derive(Clone, Default, Debug)]
pub enum Summary {
    #[default]
    Free,
    Saved {
        name: String,
        founder: usize,
        day: i32,
        cash: i32,
        office: usize,
        completed: usize,
    },
    Blocked,
}
impl From<&Game> for Summary {
    fn from(g: &Game) -> Self {
        Self::Saved {
            name: g.company.name.clone(),
            founder: g.team[0].name,
            day: g.day,
            cash: g.cash,
            office: g.office,
            completed: g.completed(),
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Choice {
    Resume,
    New,
    Copy,
}

#[derive(Default)]
pub struct Slots {
    pub active: usize,
    // Keep the original bytes, including pre-migration data. A restored lab
    // may arrive from an external backup while this window is still open.
    pub(super) source: Option<Vec<u8>>,
    recovery: Option<PathBuf>,
    pub list: [Summary; COUNT],
    pub request: Option<(usize, Choice)>,
}

impl Slots {
    /// Save to the file we loaded. If a sync client has replaced it, preserve
    /// both histories and resume the ongoing session in a free slot. If the
    /// shelf is full, keep a separate recovery file for the rest of this visit.
    pub fn persist(&mut self, base: &Path, game: &Game) -> io::Result<Option<String>> {
        let path = self
            .recovery
            .clone()
            .unwrap_or_else(|| file(base, self.active));
        let bytes = serde_json::to_vec(game)?;
        let unchanged = match (self.source.as_ref(), document(&path)) {
            (Some(original), Ok(current)) if current == *original => {
                if bytes != current {
                    replace(&path, &bytes)?;
                }
                true
            }
            (None, Err(e)) if e.kind() == io::ErrorKind::NotFound => {
                create(&path, &bytes)?;
                true
            }
            (_, Err(e))
                if !matches!(
                    e.kind(),
                    io::ErrorKind::InvalidData | io::ErrorKind::NotFound
                ) =>
            {
                return Err(e);
            }
            _ => false,
        };
        if unchanged {
            self.source = Some(bytes);
            return Ok(None);
        }
        for id in 0..COUNT {
            if id == self.active {
                continue;
            }
            match create(&file(base, id), &bytes) {
                Ok(()) => {
                    self.active = id;
                    self.source = Some(bytes);
                    self.recovery = None;
                    self.survey(base);
                    return Ok(Some(format!(
                        "Save changed elsewhere. This session continues in slot {}.",
                        id + 1
                    )));
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
                Err(e) => return Err(e),
            }
        }
        let name = format!("recovery-{}.json", stamp());
        let path = base.with_file_name(&name);
        create(&path, &bytes)?;
        self.source = Some(bytes);
        self.recovery = Some(path);
        Ok(Some(format!(
            "Save changed elsewhere. This session is in {name}."
        )))
    }

    pub fn recovery_name(&self) -> Option<&str> {
        self.recovery.as_ref()?.file_name()?.to_str()
    }

    pub fn survey(&mut self, base: &Path) {
        self.list = std::array::from_fn(|n| match read(&file(base, n)) {
            Ok(g) => Summary::from(&g),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Summary::Free,
            Err(_) => Summary::Blocked,
        });
    }
}

pub fn switch(base: &Path, app: &mut App, id: usize, choice: Choice) -> io::Result<()> {
    let old = app.files.active;
    if id >= COUNT || id == old {
        return Err(invalid());
    }
    let destination = file(base, id);
    if let Some(message) = app.files.persist(base, &app.g)? {
        // The free slot the player selected can now contain the rescue copy.
        // Let them see the revised shelf before switching away.
        app.tell(message);
        return Ok(());
    }
    let mut next = match choice {
        Choice::Resume => load(&destination)?,
        Choice::New | Choice::Copy => {
            let game = if choice == Choice::New {
                crate::fresh_lab()
            } else {
                app.g.clone()
            };
            let source = serde_json::to_vec(&game)?;
            create(&destination, &source)?;
            let mut next = App::new(game);
            next.files.source = Some(source);
            next
        }
    };
    let prefs = Preferences::capture(app);
    prefs.apply(&mut next);
    next.files.active = id;
    next.files.survey(base);
    next.mouse = app.mouse;
    next.tell(format!(
        "Lab {}    /    {}    /    Day {}",
        id + 1,
        next.g.company.name,
        next.g.day
    ));
    *app = next;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exclusive_session_is_released_on_drop() {
        let dir = env::temp_dir().join(format!(
            "frontier-lock-{}-{}",
            std::process::id(),
            crate::fresh_lab().seed
        ));
        let base = dir.join("lab.json");
        let first = lock(&base).unwrap();
        assert!(lock(&base).unwrap_err().contains("already"));
        drop(first);
        drop(lock(&base).unwrap());
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn a_changed_save_is_never_replaced_even_with_every_slot_full() {
        let dir = env::temp_dir().join(format!(
            "frontier-restore-{}-{}",
            std::process::id(),
            crate::fresh_lab().seed
        ));
        let base = dir.join("lab.json");
        let mut app = App::new(Game::default());
        let other = br#"{"version":321}"#;
        // Someone restored a backup after launch, before the first autosave.
        fs::create_dir_all(&dir).unwrap();
        fs::write(&base, other).unwrap();
        app.g.day = 37;
        assert!(app.files.persist(&base, &app.g).unwrap().is_some());
        assert_eq!(app.files.active, 1);
        let second = file(&base, 1);
        assert_eq!(read(&second).unwrap().day, 37);
        app = resume(&second).unwrap();
        app.files.active = 1;
        fs::write(file(&base, 2), other).unwrap();
        fs::write(&second, other).unwrap();
        switch(&base, &mut app, 0, Choice::Resume).unwrap();
        let rescue = app.files.recovery.clone().unwrap();
        assert_eq!(read(&rescue).unwrap().day, 37);
        app.g.day = 44;
        app.files.persist(&base, &app.g).unwrap();
        assert_eq!(read(&rescue).unwrap().day, 44);
        for id in 0..COUNT {
            assert_eq!(fs::read(file(&base, id)).unwrap(), other);
        }
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 4);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn slots_branch_and_resume_including_a_review_without_touching_other_saves() {
        let dir = env::temp_dir().join(format!(
            "frontier-branch-{}-{}",
            std::process::id(),
            crate::fresh_lab().seed
        ));
        let base = dir.join("lab.json");
        let mut app = App::new(Game::default());
        app.act(crate::ui::Action::Screen);
        assert!(!app.screen);
        app.g.rebrand("Saffron", 2, 5).unwrap();
        app.lesson.restore_badges(&[1]);
        app.g.start(Default::default()).unwrap();
        while !app.g.paused() {
            app.g.tick()
        }
        let checkpoint = app.g.cash;
        switch(&base, &mut app, 1, Choice::Copy).unwrap();
        assert!(!app.screen);
        assert_eq!(app.page, crate::ui::Page::Report);
        app.g.review(true).unwrap();
        assert!(app.g.cash < checkpoint);
        switch(&base, &mut app, 2, Choice::New).unwrap();
        assert!(!app.screen);
        assert_eq!(app.g.day, 1);
        assert_eq!(app.lesson.badges()[0], 1);
        assert_eq!(app.files.active, 2);
        assert_eq!(
            switch(&base, &mut app, 0, Choice::Copy).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(app.files.active, 2);
        switch(&base, &mut app, 0, Choice::Resume).unwrap();
        assert!(!app.screen);
        assert_eq!(app.g.cash, checkpoint);
        assert_eq!(app.g.company.name, "Saffron");
        assert_eq!(app.files.active, 0);
        assert!(app.g.run.unwrap().decision);
        assert!(!read(&file(&base, 1)).unwrap().run.unwrap().decision);
        fs::remove_dir_all(dir).unwrap();
    }
}
