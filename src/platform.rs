//! SDL2 is only used for the native window, input and audio output. All handles
//! stay on the creating thread. The renderer owns its texture until shutdown.
use crate::draw::{Canvas, H, Rect, W};
use std::{
    ffi::{CStr, CString, c_char, c_void},
    ptr::null_mut,
};

type Handle = *mut c_void;
#[repr(C)]
#[derive(Debug, PartialEq)]
struct Viewport {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}
impl Viewport {
    // Preserve the 16:9 canvas. Allow for window borders and a title bar
    // inside the desktop's work area even on a small laptop display.
    fn window_size(&self) -> (i32, i32) {
        if self.w <= 0 || self.h <= 0 {
            return (1280, 720);
        }
        let units = ((self.w - 24) / 16).min((self.h - 56) / 9).clamp(1, W / 16);
        (units * 16, units * 9)
    }
    fn fit(width: i32, height: i32) -> Self {
        let (width, height) = (width.max(0), height.max(0));
        let w = i64::from(width).min(i64::from(height) * i64::from(W) / i64::from(H)) as i32;
        let h = i64::from(height).min(i64::from(width) * i64::from(H) / i64::from(W)) as i32;
        Self {
            x: (width - w) / 2,
            y: (height - h) / 2,
            w,
            h,
        }
    }
    fn point(&self, x: i32, y: i32) -> (i32, i32) {
        // Test the bars before division. A negative scaled fraction otherwise
        // rounds to zero and looks like the first row of the playable area.
        if x < self.x || x >= self.x + self.w || y < self.y || y >= self.y + self.h {
            return (-1, -1);
        }
        (
            (i64::from(x - self.x) * i64::from(W) / i64::from(self.w)) as i32,
            (i64::from(y - self.y) * i64::from(H) / i64::from(self.h)) as i32,
        )
    }
    // SDL sends window coordinates but draws in output pixels. Apply the
    // same integer viewport used by RenderCopy, even at fractional DPI.
    fn window_point(window: (i32, i32), output: (i32, i32), x: i32, y: i32) -> (i32, i32) {
        if !(0..window.0).contains(&x) || !(0..window.1).contains(&y) {
            return (-1, -1);
        }
        let scale = |n, span, pixels| (i64::from(n) * i64::from(pixels) / i64::from(span)) as i32;
        Self::fit(output.0, output.1)
            .point(scale(x, window.0, output.0), scale(y, window.1, output.1))
    }
}
#[repr(C)]
#[derive(Default)]
struct AudioSpec {
    freq: i32,
    format: u16,
    channels: u8,
    silence: u8,
    samples: u16,
    padding: u16,
    size: u32,
    callback: Option<unsafe extern "C" fn(Handle, *mut u8, i32)>,
    userdata: Handle,
}
// Prefixes of SDL2's event structures (SDL_events.h). Access only the fields
// initialized for the reported tag. Other bytes of the union may be unused.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Header {
    kind: u32,
    timestamp: u32,
    window: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct WindowEvent {
    head: Header,
    event: u8,
    _padding: [u8; 3],
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct KeyEvent {
    head: Header,
    state: u8,
    repeat: u8,
    _padding: [u8; 2],
    scancode: i32,
    symbol: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct TextEvent {
    head: Header,
    text: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct MotionEvent {
    head: Header,
    which: u32,
    buttons: u32,
    x: i32,
    y: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct MouseEvent {
    head: Header,
    which: u32,
    button: u8,
    state: u8,
    clicks: u8,
    _padding: u8,
    // Motion uses a u32 state in place of button/state/clicks/padding.
    // Both event types put x and y at byte offsets 20 and 24.
    x: i32,
    y: i32,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct DropEvent {
    kind: u32,
    timestamp: u32,
    file: Handle,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct EditingEvent {
    head: Header,
    text: Handle,
}
#[repr(C, align(8))]
union Event {
    kind: u32,
    window: WindowEvent,
    key: KeyEvent,
    text: TextEvent,
    mouse: MouseEvent,
    motion: MotionEvent,
    drop: DropEvent,
    editing: EditingEvent,
    // SDL2 fixes sizeof(SDL_Event) at 56 for 32- and 64-bit desktops.
    storage: [u8; 56],
}

const ARGB8888: u32 = 0x16362004;
const FULLSCREEN_DESKTOP: u32 = 0x1001;
const WINDOW_RESIZABLE: u32 = 0x20;
const WINDOW_ALLOW_HIGHDPI: u32 = 0x2000;
const F32_NATIVE: u16 = if cfg!(target_endian = "little") {
    0x8120
} else {
    0x9120
};
#[link(name = "SDL2")]
unsafe extern "C" {
    fn SDL_SetMainReady();
    fn SDL_Init(flags: u32) -> i32;
    fn SDL_InitSubSystem(flags: u32) -> i32;
    fn SDL_Quit();
    fn SDL_GetError() -> *const c_char;
    fn SDL_ShowSimpleMessageBox(
        flags: u32,
        title: *const c_char,
        message: *const c_char,
        window: Handle,
    ) -> i32;
    fn SDL_SetHint(name: *const c_char, value: *const c_char) -> i32;
    fn SDL_CreateWindow(title: *const c_char, x: i32, y: i32, w: i32, h: i32, flags: u32)
    -> Handle;
    fn SDL_GetDisplayUsableBounds(display: i32, area: *mut Viewport) -> i32;
    fn SDL_SetWindowMinimumSize(win: Handle, w: i32, h: i32);
    fn SDL_GetWindowFlags(win: Handle) -> u32;
    fn SDL_CreateRGBSurfaceFrom(
        pixels: *mut u32,
        w: i32,
        h: i32,
        depth: i32,
        pitch: i32,
        r: u32,
        g: u32,
        b: u32,
        a: u32,
    ) -> Handle;
    fn SDL_SetWindowIcon(win: Handle, surface: Handle);
    fn SDL_FreeSurface(surface: Handle);
    fn SDL_CreateSystemCursor(which: i32) -> Handle;
    fn SDL_FreeCursor(cursor: Handle);
    fn SDL_SetCursor(cursor: Handle);
    fn SDL_StartTextInput();
    fn SDL_StopTextInput();
    fn SDL_DestroyWindow(win: Handle);
    fn SDL_SetWindowFullscreen(win: Handle, flags: u32) -> i32;
    fn SDL_CreateRenderer(win: Handle, index: i32, flags: u32) -> Handle;
    fn SDL_DestroyRenderer(r: Handle);
    fn SDL_GetWindowSize(win: Handle, w: *mut i32, h: *mut i32);
    fn SDL_GetRendererOutputSize(r: Handle, w: *mut i32, h: *mut i32) -> i32;
    fn SDL_CreateTexture(r: Handle, format: u32, access: i32, w: i32, h: i32) -> Handle;
    fn SDL_DestroyTexture(texture: Handle);
    fn SDL_SetTextureBlendMode(texture: Handle, mode: i32) -> i32;
    fn SDL_UpdateTexture(t: Handle, rect: *const Viewport, pixels: *const u32, pitch: i32) -> i32;
    fn SDL_RenderClear(r: Handle) -> i32;
    fn SDL_RenderCopy(r: Handle, t: Handle, src: Handle, dst: *const Viewport) -> i32;
    fn SDL_RenderPresent(r: Handle);
    fn SDL_PollEvent(e: *mut Event) -> i32;
    fn SDL_free(ptr: Handle);
    fn SDL_OpenAudioDevice(
        name: *const c_char,
        capture: i32,
        spec: *const AudioSpec,
        obtained: *mut AudioSpec,
        changes: i32,
    ) -> u32;
    fn SDL_CloseAudioDevice(id: u32);
    fn SDL_PauseAudioDevice(id: u32, pause: i32);
    fn SDL_QueueAudio(id: u32, data: *const f32, len: u32) -> i32;
}
#[derive(Debug, PartialEq, Eq)]
pub enum Input {
    Quit,
    Key(i32),
    Text(String),
    Motion(i32, i32),
    Drag(i32, i32),
    Click(i32, i32, u8),
    Blur,
    Refresh,
}
pub struct Desktop {
    window: Handle,
    r: Handle,
    tex: Handle,
    texture_ready: bool,
    audio: u32,
    cursors: [Handle; 2],
    hand: bool,
    typing: bool,
}
fn error() -> String {
    // SDL owns a null-terminated error string for the current thread.
    unsafe {
        CStr::from_ptr(SDL_GetError())
            .to_string_lossy()
            .into_owned()
    }
}
/// Best-effort startup diagnostics for GUI launches without a terminal.
/// SDL allows this call before video initialization or after SDL_Quit.
pub fn alert(message: &str) {
    let message = CString::new(message.replace('\0', "�")).unwrap();
    // Both strings remain live until SDL closes the modal dialog.
    unsafe {
        SDL_ShowSimpleMessageBox(0x10, c"Frontier Lab".as_ptr(), message.as_ptr(), null_mut());
    }
}
impl Desktop {
    pub fn open(fullscreen: bool) -> Result<Self, String> {
        Self::open_with_size(None, fullscreen)
    }
    fn open_with_size(size: Option<(i32, i32)>, fullscreen: bool) -> Result<Self, String> {
        let mut d = Self {
            window: null_mut(),
            r: null_mut(),
            tex: null_mut(),
            texture_ready: false,
            audio: 0,
            cursors: [null_mut(); 2],
            hand: false,
            typing: false,
        };
        // The pointers are validated in order before use. Drop tears down
        // partially initialized resources on any later failure.
        unsafe {
            SDL_SetMainReady();
            #[cfg(target_os = "windows")]
            SDL_SetHint(c"SDL_WINDOWS_DPI_SCALING".as_ptr(), c"1".as_ptr());
            if SDL_Init(0x20) != 0 {
                return Err(error());
            }
            SDL_SetHint(c"SDL_RENDER_SCALE_QUALITY".as_ptr(), c"linear".as_ptr());
            let (width, height) = size.unwrap_or_else(|| {
                let mut area = Viewport {
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 0,
                };
                if SDL_GetDisplayUsableBounds(0, &mut area) == 0 {
                    area.window_size()
                } else {
                    (1280, 720)
                }
            });
            let centered = 0x2fff0000;
            // Desktop fullscreen leaves the physical display mode alone.
            // SDL keeps the centered window rectangle for the first F11.
            let flags = WINDOW_RESIZABLE
                | WINDOW_ALLOW_HIGHDPI
                | if fullscreen { FULLSCREEN_DESKTOP } else { 0 };
            d.window = SDL_CreateWindow(
                c"Frontier Lab".as_ptr(),
                centered,
                centered,
                width,
                height,
                flags,
            );
            if d.window.is_null() {
                return Err(error());
            }
            if fullscreen && !d.is_fullscreen() {
                return Err("The display did not enter desktop fullscreen.".into());
            }
            SDL_SetWindowMinimumSize(d.window, width.min(960), height.min(540));
            SDL_StopTextInput();
            // The surface borrows the pixels. SDL copies its contents into
            // the window before either the surface or the pixels go away.
            let mut pixels = crate::art::window_icon();
            let surface = SDL_CreateRGBSurfaceFrom(
                pixels.as_mut_ptr(),
                128,
                128,
                32,
                512,
                0xff0000,
                0xff00,
                0xff,
                0xff000000,
            );
            if !surface.is_null() {
                SDL_SetWindowIcon(d.window, surface);
                SDL_FreeSurface(surface);
            }
            d.cursors = [SDL_CreateSystemCursor(0), SDL_CreateSystemCursor(11)];
            d.r = SDL_CreateRenderer(d.window, -1, 0);
            if d.r.is_null() {
                return Err(error());
            }
            d.create_texture()?;
            if SDL_InitSubSystem(0x10) == 0 {
                let spec = AudioSpec {
                    freq: 44100,
                    format: F32_NATIVE,
                    channels: 1,
                    samples: 1024,
                    ..Default::default()
                };
                d.audio = SDL_OpenAudioDevice(null_mut(), 0, &spec, null_mut(), 0);
                if d.audio != 0 {
                    SDL_PauseAudioDevice(d.audio, 0)
                }
            }
        }
        Ok(d)
    }
    fn create_texture(&mut self) -> Result<(), String> {
        debug_assert!(self.tex.is_null());
        self.texture_ready = false;
        // Streaming ARGB8888. The canvas stores RGB in the low 24 bits and
        // uses the high byte as padding, so disable alpha blending explicitly.
        unsafe {
            self.tex = SDL_CreateTexture(self.r, ARGB8888, 1, W, H);
            if self.tex.is_null() {
                return Err(error());
            }
            if SDL_SetTextureBlendMode(self.tex, 0) != 0 {
                let reason = error();
                SDL_DestroyTexture(self.tex);
                self.tex = null_mut();
                return Err(reason);
            }
        }
        Ok(())
    }
    fn point(&self, x: i32, y: i32) -> (i32, i32) {
        let (mut w, mut h, mut pw, mut ph) = (0, 0, 0, 0);
        unsafe {
            SDL_GetWindowSize(self.window, &mut w, &mut h);
            if SDL_GetRendererOutputSize(self.r, &mut pw, &mut ph) != 0 {
                return (-1, -1);
            }
        }
        Viewport::window_point((w, h), (pw, ph), x, y)
    }
    pub fn poll(&mut self) -> Option<Input> {
        let mut event = Event { storage: [0; 56] };
        // SDL_PollEvent returns an SDL_Event tagged by its first u32. In
        // particular, inspect text only up to the first NUL, and never read
        // an inactive variant's pointer.
        unsafe {
            while SDL_PollEvent(&mut event) != 0 {
                match event.kind {
                    0x100 => return Some(Input::Quit),
                    0x200 => {
                        return Some(match event.window.event {
                            2 | 7 | 13 => Input::Blur,   // hidden, minimized, lost keyboard focus
                            11 => Input::Motion(-1, -1), // pointer left the window
                            14 => Input::Quit,           // close the only window
                            _ => Input::Refresh,
                        });
                    }
                    0x300 if event.key.repeat == 0 => return Some(Input::Key(event.key.symbol)),
                    0x303 => {
                        if let Some(input) = self.committed_text(&event) {
                            return Some(input);
                        }
                    }
                    // SDL allocates these payloads even if we ignore dropped
                    // files, dropped text and extended IME composition.
                    0x305 => SDL_free(event.editing.text),
                    0x1000 | 0x1001 => SDL_free(event.drop.file),
                    0x400 => {
                        let (x, y) = self.point(event.mouse.x, event.mouse.y);
                        if event.motion.buttons & 1 != 0 {
                            return Some(Input::Drag(x, y));
                        }
                        return Some(Input::Motion(x, y));
                    }
                    0x401 if event.mouse.button == 1 => {
                        let (x, y) = self.point(event.mouse.x, event.mouse.y);
                        if x >= 0 {
                            return Some(Input::Click(x, y, event.mouse.clicks));
                        }
                    }
                    0x401
                        if event.mouse.button == 3
                            && self.point(event.mouse.x, event.mouse.y).0 >= 0 =>
                    {
                        return Some(Input::Key(27));
                    }
                    0x2000 => return Some(Input::Refresh), // renderer targets reset
                    0x2001 => {
                        // A device reset invalidates all textures. Rebuild
                        // on the next visible frame, including paused menus.
                        if !self.tex.is_null() {
                            SDL_DestroyTexture(self.tex);
                            self.tex = null_mut();
                        }
                        return Some(Input::Refresh);
                    }
                    _ => {}
                }
            }
        }
        None
    }
    fn committed_text(&self, event: &Event) -> Option<Input> {
        if !self.typing {
            return None;
        }
        let mut bytes = [0; 32];
        for i in 0..bytes.len() {
            // Called for SDL_TEXTINPUT only. Its UTF-8 payload ends with
            // a NUL and the remainder of the fixed buffer can be unused.
            let byte = unsafe { event.text.text[i] };
            if byte == 0 {
                return std::str::from_utf8(&bytes[..i])
                    .ok()
                    .map(|s| Input::Text(s.to_owned()));
            }
            bytes[i] = byte;
        }
        None
    }
    pub fn cursor(&mut self, hand: bool) {
        if hand != self.hand && self.cursors.iter().all(|ptr| !ptr.is_null()) {
            unsafe { SDL_SetCursor(self.cursors[hand as usize]) }
            self.hand = hand;
        }
    }
    pub fn set_typing(&mut self, active: bool) {
        if self.typing != active {
            unsafe {
                if active {
                    SDL_StartTextInput()
                } else {
                    SDL_StopTextInput()
                }
            }
            self.typing = active;
        }
    }
    fn is_fullscreen(&self) -> bool {
        unsafe { SDL_GetWindowFlags(self.window) & FULLSCREEN_DESKTOP == FULLSCREEN_DESKTOP }
    }
    pub fn fullscreen(&self, on: bool) -> Result<(), String> {
        if unsafe { SDL_SetWindowFullscreen(self.window, if on { FULLSCREEN_DESKTOP } else { 0 }) }
            != 0
        {
            Err(error())
        } else if self.is_fullscreen() != on {
            Err("The display mode did not change.".into())
        } else {
            Ok(())
        }
    }
    pub fn visible(&self) -> bool {
        // SDL_WINDOW_HIDDEN and SDL_WINDOW_MINIMIZED. The CPU compositor
        // can skip the work entirely until there is a drawable window.
        unsafe { SDL_GetWindowFlags(self.window) & (0x08 | 0x40) == 0 }
    }
    fn render(&mut self, c: &Canvas, patch: Option<Rect>) -> Result<bool, String> {
        assert_eq!(c.buf.len(), (W * H) as usize);
        // If the window is hidden or lacks a drawable, the next upload
        // must refresh all pixels before partial updates are safe again.
        let ready = std::mem::take(&mut self.texture_ready);
        unsafe {
            // Hidden and minimized windows can lose their backing surface.
            // Showing or restoring the window requests a fresh frame.
            if !self.visible() {
                return Ok(false);
            }
            let (mut width, mut height) = (0, 0);
            if SDL_GetRendererOutputSize(self.r, &mut width, &mut height) != 0 {
                return Err(error());
            }
            let viewport = Viewport::fit(width, height);
            if viewport.w == 0 || viewport.h == 0 {
                return Ok(false);
            }
            let full = Rect(0, 0, W, H);
            let Rect(x, y, w, h) = if self.tex.is_null() {
                self.create_texture()?;
                full
            } else if ready {
                patch.unwrap_or(full)
            } else {
                full
            };
            assert!((1..=W).contains(&w) && (1..=H).contains(&h));
            assert!((0..=W - w).contains(&x) && (0..=H - h).contains(&y));
            // SDL starts each source row W pixels after the last, including
            // on a partial upload. It copies w pixels per row before returning.
            let update = Viewport { x, y, w, h };
            let pixels = c.buf[(y * W + x) as usize..].as_ptr();
            if SDL_UpdateTexture(self.tex, &update, pixels, W * 4) != 0
                || SDL_RenderClear(self.r) != 0
                || SDL_RenderCopy(self.r, self.tex, null_mut(), &viewport) != 0
            {
                return Err(error());
            }
        }
        self.texture_ready = true;
        Ok(true)
    }
    pub fn present(&mut self, c: &Canvas, patch: Option<Rect>) -> Result<(), String> {
        if self.render(c, patch)? {
            unsafe { SDL_RenderPresent(self.r) }
        }
        Ok(())
    }
    pub fn effect(&self, kind: u8) {
        if self.audio == 0 || kind == 0 {
            return;
        }
        let (hz, end, duration) = match kind {
            1 => (790., 410., 0.034),
            2 => (410., 900., 0.12),
            3 => (720., 580., 0.18),
            _ => (180., 85., 0.13),
        };
        let mut phase = 0f32;
        let count = (44100. * duration) as usize;
        let samples: Vec<_> = (0..count)
            .map(|i| {
                let x = i as f32 / count as f32;
                phase += (hz + (end - hz) * x) * std::f32::consts::TAU / 44100.;
                phase.sin() * 0.09 * (1. - x).powi(2)
            })
            .collect();
        // Queued audio is copied, with the device opened in native mono F32.
        unsafe {
            SDL_QueueAudio(self.audio, samples.as_ptr(), (samples.len() * 4) as u32);
        }
    }
}
impl Drop for Desktop {
    fn drop(&mut self) {
        unsafe {
            if self.audio != 0 {
                SDL_CloseAudioDevice(self.audio)
            }
            for cursor in self.cursors {
                if !cursor.is_null() {
                    SDL_FreeCursor(cursor);
                }
            }
            if !self.r.is_null() {
                SDL_DestroyRenderer(self.r)
            }
            if !self.window.is_null() {
                SDL_DestroyWindow(self.window)
            }
            SDL_Quit()
        }
    }
}

#[cfg(test)]
mod tests;
