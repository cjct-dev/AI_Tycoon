#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]
mod art;
mod draw;
mod lesson;
mod platform;
mod save;
mod scene;
mod ui;
use draw::*;
use frontier_lab::sim::Game;
use platform::{Desktop, Input};
use std::{
    env,
    time::{Duration, Instant},
};
use ui::{Action, App, Page};

// Keep simulation tests reproducible, but give a new player a different set
// of incidents each time. From then on, RNG state lives in the saved game.
fn fresh_lab() -> Game {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1234, |v| v.subsec_nanos() ^ v.as_secs() as u32);
    Game {
        seed,
        ..Default::default()
    }
}

fn main() -> std::process::ExitCode {
    if let Err(message) = run_app() {
        eprintln!("Frontier Lab: {message}");
        let headless = env::args_os()
            .skip(1)
            .any(|arg| arg == "--smoke" || arg.to_string_lossy().ends_with(".ppm"))
            || matches!(
                env::var("SDL_VIDEODRIVER").as_deref(),
                Ok("dummy" | "offscreen")
            );
        if !headless {
            platform::alert(&message);
        }
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}

// Keep the standalone screenshot and the gallery on the same animation frame.
const SNAPSHOT_TIME: f32 = 2.25;

#[derive(Default)]
struct Pointer {
    presented: Option<(i32, i32)>,
    repeat: Option<(Page, Action)>,
    scrub: bool,
}

impl Pointer {
    fn motion(&mut self, app: &mut App, x: i32, y: i32, dragging: bool) {
        app.mouse = (x, y);
        self.scrub &= dragging;
        if self.scrub && x >= 0 {
            app.scrub_to(x);
        }
    }

    fn press(&mut self, app: &mut App, frame: &mut Canvas, t: f32, point: (i32, i32), count: u8) {
        self.scrub = false;
        app.mouse = point;
        // A double-click must never follow a button through to a confirmation,
        // buy a second item or activate a changed control in the same panel.
        if count > 1 && self.repeat.is_none() {
            return;
        }
        // Prefer the hit test from the frame the player actually clicked.
        // A motion since presentation or another queued input requires a fresh one.
        if self.presented.take() != Some(point) {
            app.draw(frame, t);
        }
        let target = app.hot.map(|a| (app.page, a));
        if count > 1 && target != self.repeat {
            self.repeat = None;
            return;
        }
        self.repeat = target.filter(|&(_, a)| {
            matches!(
                a,
                Action::Learn
                    | Action::Threshold(_)
                    | Action::Explore(_)
                    | Action::Price(_)
                    | Action::Lights
            )
        });
        if let Some(action) = app.hot {
            self.scrub = matches!(action, Action::DemoSeek(_));
            app.act(action)
        }
    }
}

fn run_app() -> Result<(), String> {
    let mut frame = Canvas::new(W, H);

    if let Some(path) = env::args_os()
        .nth(1)
        .map(std::path::PathBuf::from)
        .filter(|p| p.extension().is_some_and(|ext| ext == "ppm"))
    {
        let mut app = App::new(Game::default());
        app.draw(&mut frame, SNAPSHOT_TIME);
        return frame.ppm(&path).map_err(|e| e.to_string());
    }
    let smoke = env::args_os().any(|s| s == "--smoke");
    let base = if smoke {
        "lab.json".into()
    } else {
        save::location()?
    };
    let _session = if smoke {
        None
    } else {
        Some(save::lock(&base)?)
    };
    let prefs_path = base.with_file_name("preferences.json");
    let settings = if smoke {
        Ok(save::Preferences::default())
    } else {
        save::Preferences::read(&prefs_path)
    };
    let path = save::slots::file(
        &base,
        settings.as_ref().map_or(0, save::Preferences::active),
    );
    let mut app = if smoke {
        App::new(Game::default())
    } else {
        save::resume(&path)?
    };
    let mut prefs = if smoke {
        None
    } else {
        app.files.survey(&base);
        match settings {
            Ok(p) => {
                p.apply(&mut app);
                Some(save::Preferences::capture(&app))
            }
            Err(e) => {
                eprintln!("Preferences unavailable: {e}");
                app.tell(
                    "Cannot open preferences. Settings and badges will only last this session.",
                );
                None
            }
        }
    };
    // Choose the desktop mode before showing the first frame. A driver can
    // reject fullscreen or fail to create its renderer at desktop size.
    let mut preferred_fullscreen = app.screen;
    let mut desktop = match Desktop::open(preferred_fullscreen) {
        Ok(desktop) => desktop,
        Err(e) if preferred_fullscreen => {
            eprintln!("Fullscreen unavailable: {e}. Retrying in a window.");
            app.screen = false;
            app.tell("Fullscreen unavailable. Using a window for this session.");
            Desktop::open(false)?
        }
        Err(e) => return Err(e),
    };
    let start = Instant::now();
    let mut last = start;
    let mut elapsed = 0.;
    let mut fullscreen = app.screen;

    let mut frames = 0;
    let mut presented_at = 0.;
    let mut quit_warning = false;
    let mut retry_preferences = 0.;
    let mut warned_settings = false;
    let mut pointer = Pointer::default();
    let mut refresh_on_show = false;
    while !app.quit {
        let now = Instant::now();
        let t = start.elapsed().as_secs_f32();
        let dt = (now - last).as_secs_f32().min(0.15);
        last = now;
        let mut redraw = app.effects(dt) || frames == 0 || smoke;
        while let Some(e) = desktop.poll() {
            redraw = true;
            if !matches!(e, Input::Motion(..) | Input::Drag(..) | Input::Click(..)) {
                pointer = Pointer::default();
            }
            match e {
                Input::Quit => app.quit = true,
                Input::Blur => app.speed = 0,
                Input::Refresh => (),
                Input::Text(s) => app.text_input(&s),
                Input::Key(k) => app.key(k),
                Input::Motion(x, y) => pointer.motion(&mut app, x, y, false),
                Input::Drag(x, y) => pointer.motion(&mut app, x, y, true),
                Input::Click(x, y, n) => pointer.press(&mut app, &mut frame, t, (x, y), n),
            }
            desktop.set_typing(app.typing());
            if let Some((id, choice)) = app.files.request.take()
                && !smoke
            {
                if let Err(e) = save::slots::switch(&base, &mut app, id, choice) {
                    eprintln!("Switch failed: {e}");
                    app.tell("Could not switch labs. Your current lab is still open.");
                    app.files.survey(&base);
                } else {
                    elapsed = 0.;
                    quit_warning = false;
                }
            }
        }
        if app.screen != fullscreen {
            match desktop.fullscreen(app.screen) {
                Ok(()) => {
                    fullscreen = app.screen;
                    preferred_fullscreen = app.screen;
                    pointer = Pointer::default();
                    app.mouse = (-1, -1);
                }
                Err(e) => {
                    eprintln!("Display mode switch failed: {e}");
                    app.screen = fullscreen;
                    app.tell("Could not switch display modes.")
                }
            }
            redraw = true;
        }
        if app.playing() {
            elapsed += dt * app.speed as f32;
            if elapsed >= 2.0 {
                elapsed -= 2.;
                app.tick();
                redraw = true;
            }
        }
        if app.sound {
            desktop.effect(app.sfx)
        }
        app.sfx = 0;
        let saving = (app.save || app.quit) && !smoke;
        let mut save_notice = false;
        if saving {
            app.save = false;
            match app.files.persist(&base, &app.g) {
                Err(e) => {
                    eprintln!("Save failed: {e}");
                    save_notice = true;
                    if app.quit && quit_warning {
                        break;
                    }
                    if app.quit {
                        app.speed = 0;
                        app.tell(
                            "Save failed. Quit again to exit without saving, or press S to retry.",
                        );
                        quit_warning = true;
                        app.timer = 60.;
                    } else {
                        app.tell("Save failed. Check free space and permissions, then press S.");
                    }
                    app.quit = false;
                    redraw = true;
                }
                Ok(notice) => {
                    if let Some(message) = notice {
                        eprintln!("{message}");
                        app.speed = 0;
                        save_notice = true;
                        if app.quit {
                            app.quit = false;
                            app.tell(format!("{message} Quit again to close."));
                        } else {
                            app.tell(message);
                        }
                        app.timer = 30.;
                        redraw = true;
                    }
                    quit_warning = false;
                }
            }
        }
        // Retain the last successful preference snapshot on failure. Retry
        // on the next save or quit, or after a short backoff for transient IO.
        if (saving || t >= retry_preferences)
            && let Some(updated) = prefs
                .as_ref()
                .and_then(|p| p.changes(&app, preferred_fullscreen))
        {
            if let Err(e) = updated.write(&prefs_path) {
                eprintln!("Preferences save failed: {e}");
                if !save_notice && !quit_warning {
                    if app.quit && !warned_settings {
                        app.quit = false;
                        app.speed = 0;
                        app.tell("Lab saved. Settings and badges failed. Press S to retry or quit again.");
                        app.timer = 60.;
                        warned_settings = true;
                    } else if !warned_settings {
                        app.tell(
                            "Could not save settings or Academy progress. Retrying in 10 seconds.",
                        );
                    }
                    redraw = true;
                }
                retry_preferences = t + 10.;
            } else {
                retry_preferences = 0.;
                warned_settings = false;
                prefs = Some(updated);
            }
        }
        // Static planning panels only need to redraw on input, a resize or a
        // notification. Keep polling input even while the world is paused.
        // Events, saves and audio still run when hidden. Delay even CPU
        // animation until we can show it, then refresh the entire canvas.
        redraw |= refresh_on_show;
        refresh_on_show = !desktop.visible();
        if !refresh_on_show && (redraw || app.motion_due(presented_at, t)) {
            let patch = if redraw {
                app.draw(&mut frame, t);
                None
            } else {
                app.draw_motion(&mut frame, t)
            };
            desktop.cursor(app.hot.is_some());
            desktop.present(&frame, patch)?;
            pointer.presented = Some(app.mouse);
            presented_at = t;
        }
        frames += 1;
        if smoke && frames >= 6 {
            break;
        }
        if let Some(delay) = Duration::from_millis(33).checked_sub(now.elapsed()) {
            std::thread::sleep(delay)
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod playtest;

#[cfg(test)]
mod pointer_tests;
