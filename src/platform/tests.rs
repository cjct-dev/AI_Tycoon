use super::*;
unsafe extern "C" {
    fn SDL_PushEvent(event: *mut Event) -> i32;
    fn SDL_GetVersion(v: *mut [u8; 3]);
    fn SDL_IsTextInputActive() -> i32;
    fn SDL_GetCursor() -> Handle;
    fn SDL_GetQueuedAudioSize(id: u32) -> u32;
    fn SDL_GetWindowID(w: Handle) -> u32;
    fn SDL_GetDisplayBounds(display: i32, rect: *mut Viewport) -> i32;
    fn SDL_SetWindowSize(w: Handle, width: i32, height: i32);
    fn SDL_HideWindow(w: Handle);
    fn SDL_ShowWindow(w: Handle);
    fn SDL_RenderReadPixels(
        r: Handle,
        rect: *const Viewport,
        format: u32,
        pixels: *mut u32,
        pitch: i32,
    ) -> i32;
}

#[test]
fn desktop_sdl2_abi() {
    use std::mem::{align_of, offset_of, size_of};
    assert_eq!(size_of::<Event>(), 56);
    assert_eq!(align_of::<Event>(), 8);
    assert_eq!(size_of::<Viewport>(), 16);
    assert_eq!(offset_of!(WindowEvent, event), 12);
    assert_eq!(offset_of!(KeyEvent, repeat), 13);
    assert_eq!(offset_of!(KeyEvent, symbol), 20);
    assert_eq!(offset_of!(TextEvent, text), 12);
    assert_eq!(offset_of!(MouseEvent, button), 16);
    assert_eq!(offset_of!(MouseEvent, clicks), 18);
    assert_eq!(offset_of!(MouseEvent, x), 20);
    assert_eq!(offset_of!(MouseEvent, y), 24);
    assert_eq!(offset_of!(DropEvent, file), 8);
    assert_eq!(
        offset_of!(EditingEvent, text),
        if size_of::<Handle>() == 8 { 16 } else { 12 }
    );
    assert_eq!(offset_of!(AudioSpec, callback), 16);
    assert_eq!(offset_of!(AudioSpec, userdata), 16 + size_of::<Handle>());
    assert_eq!(size_of::<AudioSpec>(), 16 + 2 * size_of::<Handle>());
}

#[test]
fn opening_window_fits_the_usable_desktop_including_its_title_bar() {
    for (w, h) in [
        (640, 360),
        (800, 480),
        (1024, 600),
        (1280, 680),
        (1366, 728),
        (1440, 900),
        (1920, 1080),
        (3840, 2160),
    ] {
        let (width, height) = Viewport { x: 0, y: 0, w, h }.window_size();
        assert_eq!(width * 9, height * 16);
        assert!(width + 24 <= w && height + 56 <= h);
        assert!(width <= W && height <= H);
        if w >= 1600 && h >= 900 {
            assert_eq!((width, height), (W, H));
        }
    }
    assert_eq!(Viewport::fit(0, 0).window_size(), (1280, 720))
}
#[test]
fn point_maps_into_letterboxed_game() {
    assert_eq!(Viewport::fit(1280, 720).point(1024, 300), (1152, 337));
    for (w, h) in [
        (1280, 960),
        (1920, 1080),
        (2560, 1080),
        (3840, 2160),
        (3840, 2880),
    ] {
        let v = Viewport::fit(w, h);
        assert_eq!(v.point(w / 2, h / 2), (W / 2, H / 2));
        assert_eq!(v.point(v.x, v.y), (0, 0));
        for outside in [
            (v.x - 1, h / 2),
            (w / 2, v.y - 1),
            (v.x + v.w, h / 2),
            (w / 2, v.y + v.h),
        ] {
            assert_eq!(v.point(outside.0, outside.1), (-1, -1));
        }
    }
    assert_eq!(Viewport::fit(0, 0).point(0, 0), (-1, -1));
    assert_eq!(Viewport::fit(1280, 960).point(i32::MIN, i32::MAX), (-1, -1));
}

#[test]
fn window_input_uses_the_rendered_viewport_at_fractional_and_high_dpi() {
    for (window, output) in [
        ((1280, 800), (2560, 1600)),
        ((1536, 864), (1920, 1080)),
        ((1366, 768), (1708, 960)),
        ((1365, 769), (2048, 1154)),
        ((1720, 720), (3440, 1440)),
        ((768, 1024), (1536, 2048)),
    ] {
        let v = Viewport::fit(output.0, output.1);
        for (x, y) in [
            (0, 0),
            (window.0 / 2, window.1 / 2),
            (window.0 / 3, window.1 / 3),
            (window.0 - 1, window.1 - 1),
            (-1, 0),
            (window.0, 0),
            (0, window.1),
        ] {
            let pixel = (x * output.0 / window.0, y * output.1 / window.1);
            assert_eq!(
                Viewport::window_point(window, output, x, y),
                v.point(pixel.0, pixel.1)
            );
        }
    }
    // At 125% scale, the renderer's top bar ends between logical pixels.
    assert_eq!(
        Viewport::window_point((1280, 800), (1600, 1000), 640, 39),
        (-1, -1)
    );
    assert_eq!(
        Viewport::window_point((1280, 800), (1600, 1000), 640, 40),
        (720, 0)
    );
    assert_eq!(Viewport::window_point((0, 0), (0, 0), 0, 0), (-1, -1));
}

// Use the SDL event queue just as a window driver does. Start with
// zero-filled storage so SDL can copy all 56 bytes of a short event.
fn push(f: impl FnOnce(&mut Event)) {
    let mut e = Event { storage: [0; 56] };
    f(&mut e);
    assert_eq!(unsafe { SDL_PushEvent(&mut e) }, 1, "{}", error());
}
fn inputs(d: &mut Desktop) -> Vec<Input> {
    std::iter::from_fn(|| d.poll()).collect()
}
fn pixel(d: &Desktop, x: i32, y: i32) -> u32 {
    let mut value = 0u32;
    let rect = Viewport { x, y, w: 1, h: 1 };
    assert_eq!(
        unsafe { SDL_RenderReadPixels(d.r, &rect, ARGB8888, &mut value, 4) },
        0,
        "{}",
        error()
    );
    value & 0xffffff
}
fn text_entry(d: &mut Desktop, window: u32) {
    use crate::ui::{Action, Page};
    use frontier_lab::sim::Game;
    // SDL2-compat 2.32.76 crashes on synthetic SDL_PushEvent(TEXTINPUT).
    // Feed the same SDL2 struct into the decoder, and use the real queue
    // for the keys that edit and commit this name.
    let text = |bytes: &[u8]| {
        let mut message = TextEvent {
            head: Header {
                kind: 0x303,
                window,
                ..Default::default()
            },
            ..Default::default()
        };
        message.text[..bytes.len()].copy_from_slice(bytes);
        message
    };
    let key = |symbol, repeat| {
        push(|e| {
            e.key = KeyEvent {
                head: Header {
                    kind: 0x300,
                    window,
                    ..Default::default()
                },
                state: 1,
                repeat,
                symbol,
                ..Default::default()
            }
        })
    };
    let mut app = crate::ui::App::new(Game::default());
    app.act(Action::Show(Page::Profile));
    app.act(Action::Rename);
    d.set_typing(app.typing());
    assert_ne!(unsafe { SDL_IsTextInputActive() }, 0);
    // SDL delivers UTF-8 in chunks of up to 31 bytes. The desktop layer
    // preserves every code point. The profile handles its alphabet limit.
    let full = "1234567890123456789012345678901";
    let decode = |bytes: &[u8]| d.committed_text(&Event { text: text(bytes) });
    assert_eq!(decode(full.as_bytes()), Some(Input::Text(full.into())));
    assert_eq!(decode(&[0xff, 0xfe]), None);
    assert_eq!(decode(&[b'a'; 32]), None);
    let mut version = [0; 3];
    unsafe { SDL_GetVersion(&mut version) };
    for chunk in ["Nova λ", "32x"] {
        let Some(Input::Text(s)) = decode(chunk.as_bytes()) else {
            panic!("missing text");
        };
        assert_eq!(s, chunk);
        if version < [2, 32, 50] {
            // Classic SDL2, including the packaged Linux runtime.
            push(|e| e.text = text(chunk.as_bytes()));
        } else {
            app.text_input(&s);
        }
    }
    key(8, 0);
    key(8, 1); // held key
    key(13, 0);
    while let Some(event) = d.poll() {
        match event {
            Input::Text(s) => app.text_input(&s),
            Input::Key(k) => app.key(k),
            _ => panic!("unexpected profile input {event:?}"),
        }
        d.set_typing(app.typing());
    }
    assert_eq!(app.g.company.name, "Nova 32");
    assert!(!d.typing);
    assert_eq!(unsafe { SDL_IsTextInputActive() }, 0);
    assert_eq!(
        d.committed_text(&Event {
            text: text(b"ignored")
        }),
        None
    );
}

fn pointer_and_focus(d: &mut Desktop, window: u32) {
    let mouse = |kind, button, clicks, x, y| {
        push(|e| {
            e.mouse = MouseEvent {
                head: Header {
                    kind,
                    window,
                    ..Default::default()
                },
                button,
                state: u8::from(kind == 0x401),
                clicks,
                x,
                y,
                ..Default::default()
            }
        })
    };
    mouse(0x400, 0, 0, 1024, 300);
    push(|event| {
        event.motion = MotionEvent {
            head: Header {
                kind: 0x400,
                window,
                ..Default::default()
            },
            buttons: 1,
            x: 1024,
            y: 300,
            ..Default::default()
        }
    });
    // Keep the actual down count so the app can distinguish a repeat
    // on a stepper from an accidental second press on a new dialog.
    for n in 1..=2 {
        mouse(0x401, 1, n, 1024, 300);
        mouse(0x402, 1, n, 1024, 300);
    }
    mouse(0x401, 3, 1, 1024, 300);
    assert_eq!(
        inputs(d),
        [
            Input::Motion(1152, 337),
            Input::Drag(1152, 337),
            Input::Click(1152, 337, 1),
            Input::Click(1152, 337, 2),
            Input::Key(27)
        ]
    );
    for event in [13, 12, 11, 7, 9, 2, 14] {
        push(|e| {
            e.window = WindowEvent {
                head: Header {
                    kind: 0x200,
                    window,
                    ..Default::default()
                },
                event,
                ..Default::default()
            }
        });
    }
    assert_eq!(
        inputs(d),
        [
            Input::Blur,
            Input::Refresh,
            Input::Motion(-1, -1),
            Input::Blur,
            Input::Refresh,
            Input::Blur,
            Input::Quit
        ]
    );

    let available = d.cursors.iter().all(|c| !c.is_null());
    for hand in [true, true, false] {
        d.cursor(hand);
        if available {
            assert_eq!(unsafe { SDL_GetCursor() }, d.cursors[hand as usize]);
        }
        assert_eq!(d.hand, hand && available);
    }

    // Shrink within the original surface. Some offscreen EGL drivers
    // keep a fixed-size 1280 by 720 backing buffer after a window resize.
    unsafe { SDL_SetWindowSize(d.window, 1024, 720) }
    assert!(inputs(d).contains(&Input::Refresh));
    mouse(0x401, 1, 1, 512, 71); // top black bar
    mouse(0x401, 3, 1, 512, 71);
    mouse(0x400, 0, 0, 512, 72);
    mouse(0x401, 1, 1, 512, 360);
    assert_eq!(
        inputs(d),
        [Input::Motion(720, 0), Input::Click(720, 405, 1)]
    );
}
fn presentation(d: &mut Desktop) {
    let mut frame = Canvas::new(W, H);
    frame.buf.fill(0x123456);
    assert!(d.render(&frame, None).unwrap());
    // Read the backbuffer before presenting. Its contents are undefined
    // after SDL_RenderPresent. Check letterboxing as well as RGB order.
    assert_eq!(pixel(d, 512, 360), 0x123456);
    assert_eq!(pixel(d, 512, 50), 0);
    // A region upload must leave the rest of the texture intact.
    frame.buf.fill(0xa1b2c3);
    let patch = Some(Rect(610, 336, 220, 128));
    assert!(d.render(&frame, patch).unwrap());
    assert_eq!(pixel(d, 512, 360), 0xa1b2c3);
    assert_eq!(pixel(d, 100, 300), 0x123456);
    d.present(&frame, None).unwrap();
    // Generate actual driver focus and visibility notifications.
    unsafe { SDL_HideWindow(d.window) }
    assert!(inputs(d).contains(&Input::Blur));
    assert!(!d.visible());
    assert!(!d.render(&frame, None).unwrap());
    push(|e| e.kind = 0x2000);
    push(|e| e.kind = 0x2001);
    assert_eq!(inputs(d), [Input::Refresh, Input::Refresh]);
    assert!(d.tex.is_null());
    unsafe { SDL_ShowWindow(d.window) }
    assert!(inputs(d).contains(&Input::Refresh));
    assert!(d.visible());
    frame.buf.fill(0xb95c12);
    // Renderer resets invalidate even pixels outside the next patch.
    assert!(d.render(&frame, patch).unwrap());
    assert_eq!(pixel(d, 100, 300), 0xb95c12);
    assert_eq!(pixel(d, 512, 360), 0xb95c12);
    d.present(&frame, None).unwrap();
}

fn display_modes() {
    use crate::ui::{Action, App, Page};
    use frontier_lab::sim::Game;

    let mut app = App::new(Game::default());
    assert!(app.screen);
    let mut d = Desktop::open(app.screen).unwrap();
    let window = unsafe { SDL_GetWindowID(d.window) };
    let size = |d: &Desktop| {
        let (mut w, mut h) = (0, 0);
        unsafe { SDL_GetWindowSize(d.window, &mut w, &mut h) }
        (w, h)
    };
    let mut bounds = Viewport::fit(0, 0);
    assert_eq!(unsafe { SDL_GetDisplayBounds(0, &mut bounds) }, 0);
    let desktop = (bounds.w, bounds.h);
    assert_eq!(unsafe { SDL_GetDisplayUsableBounds(0, &mut bounds) }, 0);
    let windowed = bounds.window_size();
    let mut c = Canvas::new(W, H);
    let press_key = |d: &mut Desktop, app: &mut App, code| {
        inputs(d);
        push(|e| {
            e.key = KeyEvent {
                head: Header {
                    kind: 0x300,
                    window,
                    ..Default::default()
                },
                symbol: code,
                ..Default::default()
            }
        });
        assert_eq!(inputs(d), [Input::Key(code)]);
        app.key(code);
    };

    assert!(d.is_fullscreen());
    assert_eq!(size(&d), desktop);
    c.buf.fill(0x456789);
    assert!(d.render(&c, None).unwrap());
    assert_eq!(pixel(&d, desktop.0 / 2, desktop.1 / 2), 0x456789);
    let v = Viewport::fit(desktop.0, desktop.1);
    if v.x > 0 || v.y > 0 {
        // On the offscreen EGL driver only the lower rows are readable
        // after entering fullscreen from a shorter backing surface.
        assert_eq!(pixel(&d, 0, desktop.1 - 1), 0);
        assert_eq!(d.point(0, 0), (-1, -1));
    }
    // Esc still opens the menu. Activate its real windowed button at
    // physical coordinates, then return to fullscreen using the keyboard.
    press_key(&mut d, &mut app, 27);
    assert_eq!(app.page, Page::Menu);
    app.draw(&mut c, 0.);
    let crate::draw::Rect(x, y, w, h) = app
        .buttons
        .iter()
        .find(|(_, a)| *a == Action::Screen)
        .unwrap()
        .0;
    assert!(
        c.labels
            .iter()
            .any(|(_, s)| s.contains("Switch to windowed"))
    );
    push(|e| {
        e.mouse = MouseEvent {
            head: Header {
                kind: 0x401,
                window,
                ..Default::default()
            },
            x: v.x + (x + w / 2) * v.w / W,
            y: v.y + (y + h / 2) * v.h / H,
            button: 1,
            clicks: 1,
            ..Default::default()
        }
    });
    let events = inputs(&mut d);
    let [Input::Click(mx, my, n)] = events[..] else {
        panic!("Expected a menu click, got {events:?}")
    };
    crate::Pointer::default().press(&mut app, &mut c, 0., (mx, my), n);
    assert!(!app.screen);
    d.fullscreen(app.screen).unwrap();
    inputs(&mut d);
    assert!(!d.is_fullscreen());
    assert_eq!(size(&d), windowed);
    let center = (windowed.0 / 2, windowed.1 / 2);
    assert_eq!(
        d.point(center.0, center.1),
        Viewport::fit(windowed.0, windowed.1).point(center.0, center.1)
    );
    app.draw(&mut c, 0.);
    assert!(
        c.labels
            .iter()
            .any(|(_, s)| s.contains("Switch to fullscreen"))
    );
    d.present(&c, None).unwrap();
    for expected in [true, false] {
        press_key(&mut d, &mut app, 1073741892);
        assert_eq!(app.screen, expected);
        d.fullscreen(app.screen).unwrap();
        inputs(&mut d);
        assert_eq!(d.is_fullscreen(), expected);
        assert_eq!(size(&d), if expected { desktop } else { windowed });
        d.present(&c, None).unwrap();
    }
}

// SDL is process-global. Exercise a single window and event queue with
// inert drivers, even if the other game tests run in parallel.
#[test]
#[ignore = "run with SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy"]
fn native_events() {
    assert!(matches!(
        std::env::var("SDL_VIDEODRIVER").as_deref(),
        Ok("dummy" | "offscreen")
    ));
    assert_eq!(std::env::var("SDL_AUDIODRIVER").as_deref(), Ok("dummy"));
    // Start at a known size so mouse coordinates are reproducible across drivers.
    let mut d = Desktop::open_with_size(Some((1280, 720)), false).unwrap();
    let window = unsafe { SDL_GetWindowID(d.window) };
    assert_ne!(window, 0);
    inputs(&mut d);
    text_entry(&mut d, window);
    pointer_and_focus(&mut d, window);
    presentation(&mut d);
    assert_ne!(d.audio, 0);
    unsafe { SDL_PauseAudioDevice(d.audio, 1) }
    d.effect(1);
    assert!(unsafe { SDL_GetQueuedAudioSize(d.audio) } > 0);
    push(|e| e.kind = 0x100);
    assert_eq!(inputs(&mut d), [Input::Quit]);
    drop(d);
    display_modes();
}
