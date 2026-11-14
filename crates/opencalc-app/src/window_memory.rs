//! Remembering the window between runs.
//!
//! eframe can do this itself, but it saves the window's current size, which for a
//! maximized window is the whole screen: restored, the window is screen-sized and
//! un-maximizing does nothing. This keeps the size and position of the normal
//! (restored) window apart from whether it was maximized.

use eframe::egui;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Memory {
    /// Inner size of the window when it was neither maximized nor minimized.
    pub size: Option<[f32; 2]>,
    /// Outer position of the window in the same state.
    pub pos: Option<[f32; 2]>,
    pub maximized: bool,
}

static CURRENT: Mutex<Memory> = Mutex::new(Memory {
    size: None,
    pos: None,
    maximized: false,
});

/// Sizes seen while the window looked normal, newest last. The window's state can
/// lag behind its size (a window just maximized still reports "not maximized" for
/// a frame or two), so a size only counts once it has stood for `SETTLE`.
static RECENT: Mutex<Seen> = Mutex::new(Vec::new());
type Seen = Vec<(Instant, [f32; 2], [f32; 2])>;
const SETTLE: Duration = Duration::from_millis(500);

fn file() -> Option<PathBuf> {
    crate::instance::default_dir().map(|d| d.join("window"))
}

pub fn to_text(m: &Memory) -> String {
    let mut text = format!("maximized={}\n", m.maximized);
    if let Some([w, h]) = m.size {
        text += &format!("size={w} {h}\n");
    }
    if let Some([x, y]) = m.pos {
        text += &format!("pos={x} {y}\n");
    }
    text
}

pub fn from_text(text: &str) -> Memory {
    let pair = |v: &str| {
        let mut it = v.split_whitespace().map(|n| n.parse::<f32>());
        match (it.next(), it.next()) {
            (Some(Ok(a)), Some(Ok(b))) if a.is_finite() && b.is_finite() => Some([a, b]),
            _ => None,
        }
    };
    let mut m = Memory::default();
    for line in text.lines() {
        match line.split_once('=') {
            Some(("maximized", v)) => m.maximized = v.trim() == "true",
            Some(("size", v)) => m.size = pair(v),
            Some(("pos", v)) => m.pos = pair(v),
            _ => {}
        }
    }
    m
}

/// Reads the remembered window and applies it to the viewport being built.
pub fn restore(builder: egui::ViewportBuilder) -> egui::ViewportBuilder {
    let m = file()
        .and_then(|f| std::fs::read_to_string(f).ok())
        .map(|t| from_text(&t))
        .unwrap_or_default();
    if let Ok(mut current) = CURRENT.lock() {
        *current = m;
    }
    let mut builder = builder;
    if let Some(size) = m.size.filter(|s| usable(*s)) {
        builder = builder.with_inner_size(size);
    }
    if let Some(pos) = m.pos {
        builder = builder.with_position(pos);
    }
    // Maximized later, by `track`: a window created maximized restores to the wrong
    // size on Windows.
    builder
}

fn usable(size: [f32; 2]) -> bool {
    size[0] >= crate::MIN_WIDTH && size[1] >= crate::MIN_HEIGHT
}

/// Called every frame: notes the window's state while it is in its normal form.
pub fn track(ctx: &egui::Context) {
    static MAXIMIZED_AT: Mutex<Option<Instant>> = Mutex::new(None);
    if let (Ok(mut at), Ok(m)) = (MAXIMIZED_AT.lock(), CURRENT.lock()) {
        match *at {
            None => {
                *at = Some(Instant::now());
                if m.maximized {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                }
            }
            // The window takes a moment to report that it was maximized.
            Some(t) if m.maximized && t.elapsed() < Duration::from_secs(1) => return,
            Some(_) => {}
        }
    }
    let (maximized, minimized, fullscreen, inner, outer) = ctx.input(|i| {
        let v = i.viewport();
        (
            v.maximized.unwrap_or(false),
            v.minimized.unwrap_or(false),
            v.fullscreen.unwrap_or(false),
            v.inner_rect,
            v.outer_rect,
        )
    });
    let (Ok(mut m), Ok(mut recent)) = (CURRENT.lock(), RECENT.lock()) else {
        return;
    };
    if minimized {
        return;
    }
    let now = Instant::now();
    m.maximized = maximized || fullscreen;
    if m.maximized {
        // Whatever was seen just before may have been the maximized frame.
        recent.retain(|(t, ..)| now.duration_since(*t) >= SETTLE);
        commit(&mut m, &mut recent, now, SETTLE);
        return;
    }
    if let (Some(inner), Some(outer)) = (inner, outer) {
        if usable([inner.width(), inner.height()]) {
            recent.push((
                now,
                [inner.width(), inner.height()],
                [outer.min.x, outer.min.y],
            ));
        }
    }
    commit(&mut m, &mut recent, now, SETTLE);
}

/// Makes the newest entry at least `age` old the remembered window.
fn commit(m: &mut Memory, recent: &mut Seen, now: Instant, age: Duration) {
    if let Some(i) = recent
        .iter()
        .rposition(|(t, ..)| now.duration_since(*t) >= age)
    {
        m.size = Some(recent[i].1);
        m.pos = Some(recent[i].2);
        recent.drain(..=i);
    }
}

/// Writes the remembered window; a failure costs only the memory of the window.
pub fn save() {
    let (Some(file), Ok(mut m), Ok(mut recent)) = (file(), CURRENT.lock(), RECENT.lock()) else {
        return;
    };
    // Quitting while the window stands as it is: what was last seen counts.
    commit(&mut m, &mut recent, Instant::now(), Duration::ZERO);
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(file, to_text(&m));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let m = Memory {
            size: Some([1280.0, 780.0]),
            pos: Some([-20.0, 40.5]),
            maximized: true,
        };
        assert_eq!(from_text(&to_text(&m)), m);
    }

    #[test]
    fn garbage_gives_defaults() {
        assert_eq!(from_text("size=abc\npos=1\n???"), Memory::default());
    }
}
