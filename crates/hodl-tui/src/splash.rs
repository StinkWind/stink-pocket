//! STINK.BOOT optical acquisition animation before the lock / onboarding
//! screen. Any keypress aborts immediately. Disable with `[ui] splash =
//! false` in `~/.config/hodl/config.toml`.

use std::time::{Duration, Instant};

use anyhow::Result;
use crossterm::event;
use ratatui::Terminal;
use ratatui::backend::Backend;
use ratatui::style::{Color, Style};

/// Embedded art block. Single source of truth — apps/hodl re-uses this for
/// the --help banner.
pub const ART: &str = include_str!("splash/art.txt");

/// Number of rows in the art block.
pub const ROWS: u16 = 5;

/// Number of cols in the art block.
pub const COLS: u16 = 33;

/// Cursor path tracing H, O, D, L letterforms.
///
/// Art layout (5 rows × 33 cols). Each entry is (row, col, letter_char).
/// Non-space glyph positions come from the ANSI Regular figlet art:
///   H: left-vert cols 0-1 rows 0-4; crossbar row 2 cols 0-6; right-vert cols 5-6
///   O: outer ring cols 8-15 rows 0-4
///   D: left-vert cols 17-18; rounded right bulge cols 22-23
///   L: vert cols 25-26 rows 0-4; bottom bar cols 25-32 row 4
///
/// Trace order per letter matches the hjkl preset style.
#[rustfmt::skip]
pub const PATH: &[(u8, u8, char)] = &[
    // H: left vertical top→bottom
    (0, 0, 'h'), (0, 1, 'h'),
    (1, 0, 'h'), (1, 1, 'h'),
    (2, 0, 'h'), (2, 1, 'h'),
    (3, 0, 'h'), (3, 1, 'h'),
    (4, 0, 'h'), (4, 1, 'h'),
    // H: crossbar left→right (row 2)
    (2, 2, 'h'), (2, 3, 'h'), (2, 4, 'h'), (2, 5, 'h'), (2, 6, 'h'),
    // H: right vertical bottom→top
    (4, 5, 'h'), (4, 6, 'h'),
    (3, 5, 'h'), (3, 6, 'h'),
    (1, 5, 'h'), (1, 6, 'h'),
    (0, 5, 'h'), (0, 6, 'h'),
    // O: top row left→right (row 0, cols 8-15)
    (0, 8, 'o'), (0, 9, 'o'),
    (0, 10, 'o'), (0, 11, 'o'), (0, 12, 'o'), (0, 13, 'o'),
    (0, 14, 'o'), (0, 15, 'o'),
    // O: right vertical top→bottom
    (1, 14, 'o'), (1, 15, 'o'),
    (2, 14, 'o'), (2, 15, 'o'),
    (3, 14, 'o'), (3, 15, 'o'),
    // O: bottom row right→left (row 4, cols 9-15)
    (4, 14, 'o'), (4, 15, 'o'),
    (4, 13, 'o'), (4, 12, 'o'), (4, 11, 'o'), (4, 10, 'o'),
    (4, 9, 'o'),
    // O: left vertical bottom→top
    (3, 8, 'o'), (3, 9, 'o'),
    (2, 8, 'o'), (2, 9, 'o'),
    (1, 8, 'o'), (1, 9, 'o'),
    // D: left vertical top→bottom
    (0, 17, 'd'), (0, 18, 'd'),
    (1, 17, 'd'), (1, 18, 'd'),
    (2, 17, 'd'), (2, 18, 'd'),
    (3, 17, 'd'), (3, 18, 'd'),
    (4, 17, 'd'), (4, 18, 'd'),
    // D: top row left→right (row 0, cols 19-23)
    (0, 19, 'd'), (0, 20, 'd'), (0, 21, 'd'),
    (0, 22, 'd'), (0, 23, 'd'),
    // D: right vertical top→bottom (cols 22-23)
    (1, 22, 'd'), (1, 23, 'd'),
    (2, 22, 'd'), (2, 23, 'd'),
    (3, 22, 'd'), (3, 23, 'd'),
    // D: bottom row right→left (row 4, cols 17-23)
    (4, 22, 'd'), (4, 23, 'd'),
    (4, 21, 'd'), (4, 20, 'd'), (4, 19, 'd'),
    (4, 18, 'd'), (4, 17, 'd'),
    // L: vertical top→bottom
    (0, 25, 'l'), (0, 26, 'l'),
    (1, 25, 'l'), (1, 26, 'l'),
    (2, 25, 'l'), (2, 26, 'l'),
    (3, 25, 'l'), (3, 26, 'l'),
    (4, 25, 'l'), (4, 26, 'l'),
    // L: bottom bar left→right (row 4, cols 27-32)
    (4, 27, 'l'), (4, 28, 'l'), (4, 29, 'l'),
    (4, 30, 'l'), (4, 31, 'l'), (4, 32, 'l'),
];

const SKULL: &str = include_str!("splash/stink-skull.txt");
const COMPACT: &str = include_str!("splash/stink-skull-compact.txt");
const LOCAL_RELEASE: &str = "2026-12-06";
const FRAME_MS: u64 = 68;
const FRAMES: usize = 54;

fn art(width: u16, height: u16) -> Vec<&'static str> {
    let source = if width >= 36 {
        SKULL
    } else if width >= 22 {
        COMPACT
    } else {
        ""
    };
    source
        .lines()
        .take(height.saturating_sub(12) as usize)
        .collect()
}

fn draw_intro(f: &mut ratatui::Frame, frame: usize, host: &str) {
    let area = f.area();
    let green = Color::Indexed(154);
    let dim = Color::Indexed(65);
    let amber = Color::Yellow;
    let art = art(area.width, area.height);
    let width = art
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0) as u16;
    let panel = width.max(37).min(area.width);
    let x = area.x + (area.width - panel) / 2;
    let skull_x = x + (panel - width.min(panel)) / 2;
    let y = area.y + area.height.saturating_sub(art.len() as u16 + 11) / 2;
    let bottom = y + art.len() as u16 + 3;
    let buf = f.buffer_mut();
    let mut put = |px: u16, py: u16, text: &str, color: Color| {
        if px < area.right() && py < area.bottom() {
            buf.set_stringn(
                px,
                py,
                text,
                (area.right() - px) as usize,
                Style::default().fg(color),
            );
        }
    };
    if area.height >= 24 && area.width >= 55 {
        for gy in (area.y + 1..area.bottom().saturating_sub(1)).step_by(2) {
            for gx in (area.x + 2 + gy % 4..area.right().saturating_sub(1)).step_by(4) {
                if gy < y.saturating_sub(1)
                    || gy > bottom + 6
                    || gx < x.saturating_sub(4)
                    || gx > x + panel + 4
                {
                    put(gx, gy, ".", dim);
                }
            }
        }
    }
    put(
        x,
        y,
        "// STINK.POCKET : CAPITAL ACQUISITION",
        if frame < 12 { amber } else { green },
    );
    let total: usize = art.iter().map(|line| line.chars().count()).sum();
    let mut remaining = (frame * total / 36).min(total);
    for (i, line) in art.iter().enumerate() {
        if remaining == 0 {
            break;
        }
        let count = line.chars().count();
        let visible: String = line.chars().take(remaining).collect();
        put(
            skull_x,
            y + 2 + i as u16,
            &visible,
            if frame < 12 { amber } else { green },
        );
        if remaining < count {
            put(skull_x + remaining as u16, y + 2 + i as u16, "█", green);
            break;
        }
        remaining -= count;
    }
    put(x, bottom, "$$$ S T I N K . P O C K E T $$$", green);
    put(
        x,
        bottom + 1,
        &format!("HARDENED / v{}", env!("CARGO_PKG_VERSION")),
        green,
    );
    put(x, bottom + 2, &format!("RELEASE {}", LOCAL_RELEASE), dim);
    let phases = [
        "01 / PHOSPHOR IGNITION",
        "02 / $$$ WALLET INTERFACE",
        "03 / HOST IDENT",
        "04 / CAPITAL DISPLAY",
        "05 / LOCK / ONBOARDING",
    ];
    let phase = if (20..30).contains(&frame) {
        format!("03 / HOST: {host}")
    } else {
        phases[(frame / 10).min(4)].to_owned()
    };
    put(x, bottom + 3, &phase, green);
    let cells = 30usize.min((area.right() - x) as usize);
    let filled = frame * cells / (FRAMES - 1);
    put(x, bottom + 5, &"░".repeat(cells), dim);
    put(x, bottom + 5, &"█".repeat(filled), green);
    if filled < cells {
        put(x + filled as u16, bottom + 5, "▓", Color::LightGreen);
    }
    put(
        x,
        bottom + 6,
        &format!("INTRO {:03}% / ANY KEY TO SKIP", frame * 100 / (FRAMES - 1)),
        dim,
    );
}

/// Play the approved STINK.BOOT acquisition animation; no wallet operations.
pub fn run<B: Backend>(terminal: &mut Terminal<B>, enabled: bool) -> Result<()>
where
    B::Error: Send + Sync + 'static,
{
    use std::io::IsTerminal;
    if !enabled || !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Ok(());
    }
    let host =
        std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_else(|_| "unknown".into());
    let host: String = host
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '.')
        .take(64)
        .collect();
    for frame in 0..FRAMES {
        terminal.draw(|f| draw_intro(f, frame, &host))?;
        let start = Instant::now();
        let duration = Duration::from_millis(FRAME_MS);
        while let Some(left) = duration.checked_sub(start.elapsed()) {
            if !event::poll(left)? {
                break;
            }
            if matches!(event::read()?, event::Event::Key(_)) {
                terminal.clear()?;
                return Ok(());
            }
        }
    }
    terminal.clear()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use hjkl_splash::{Layout, Splash};

    #[test]
    fn branded_banner_fits_terminal() {
        use ratatui::backend::TestBackend;
        for (w, h) in [(10, 5), (20, 12), (36, 24), (80, 30), (120, 40)] {
            let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
            for frame in [0, 12, 36, 53] {
                t.draw(|f| draw_intro(f, frame, "test-host")).unwrap();
            }
        }
        assert_eq!(art(80, 40).len(), 15);
        let mut t = Terminal::new(TestBackend::new(120, 40)).unwrap();
        t.draw(|f| draw_intro(f, 53, "test-host")).unwrap();
        let buf = t.backend().buffer();
        let rows: Vec<String> = (0..40)
            .map(|y| (0..120).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect();
        assert!(rows.iter().any(|r| r.contains("INTRO 100%")));
        assert!(rows.iter().any(|r| r.contains(&"█".repeat(30))));
    }

    #[test]
    fn splash_constructs_without_panic() {
        let _splash = Splash::new(ART, PATH);
    }

    #[test]
    fn splash_fixed_tick_constructs() {
        // 0.2 dropped the mutable advance() API in favour of a wall-clock
        // time source; for tests we pin the tick.
        let splash = Splash::fixed_tick(ART, PATH, 50);
        assert_eq!(splash.tick(), 50);
    }

    #[test]
    fn splash_cells_yields_entries() {
        let splash = Splash::fixed_tick(ART, PATH, 5);
        let layout = Layout::centered(120, 40, ROWS, COLS);
        let cells: Vec<_> = splash.cells(layout).collect();
        assert!(!cells.is_empty(), "cells() should yield at least one entry");
    }

    #[test]
    fn path_covers_all_four_letters() {
        // Verify at least one entry per letter.
        let has_h = PATH.iter().any(|(_, _, ch)| *ch == 'h');
        let has_o = PATH.iter().any(|(_, _, ch)| *ch == 'o');
        let has_d = PATH.iter().any(|(_, _, ch)| *ch == 'd');
        let has_l = PATH.iter().any(|(_, _, ch)| *ch == 'l');
        assert!(has_h, "PATH missing H entries");
        assert!(has_o, "PATH missing O entries");
        assert!(has_d, "PATH missing D entries");
        assert!(has_l, "PATH missing L entries");
    }

    #[test]
    fn path_len_in_expected_range() {
        assert!(
            PATH.len() >= 60 && PATH.len() <= 120,
            "PATH has {} entries; expected 60–120",
            PATH.len()
        );
    }
}
