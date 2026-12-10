//! Receive screen — QR code + address display + clipboard yank.
//!
//! QR rendering uses two-row half-block characters (`▀` / `▄` / ` ` / `█`):
//! each terminal character encodes two vertically-stacked QR pixels, so the
//! rendered QR is half the module count tall in terminal rows.
//!
//! `y` yanks the address to the system clipboard via
//! [`crate::clipboard::ClipboardHandle`] (OSC 52 fallback works over SSH).

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use hodl_core::{Address, ChainId};
use qrcode::QrCode;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::clipboard::ClipboardHandle;

/// Action emitted to the parent app loop.
#[derive(Debug)]
pub enum ReceiveAction {
    /// Return to the account screen.
    Back,
    /// Quit the application.
    Quit,
    /// Open the contextual help overlay.
    ShowHelp,
}

pub struct ReceiveState {
    pub address: Address,
    pub deriv_path: String,
    qr_lines: Vec<String>,
    yank_flash: Option<String>,
}

impl ReceiveState {
    pub fn new(address: Address, deriv_path: String) -> Self {
        let qr_lines = render_qr(address.as_str());
        Self {
            address,
            deriv_path,
            qr_lines,
            yank_flash: None,
        }
    }

    /// Keybind reference for the contextual help overlay.
    pub fn help_lines(&self) -> Vec<(String, String)> {
        vec![
            ("y".into(), "Copy address to clipboard".into()),
            ("q / Esc".into(), "Back to accounts".into()),
            ("Ctrl+C / Ctrl+D".into(), "Quit".into()),
            ("?".into(), "Show this help".into()),
        ]
    }

    pub fn handle_key(
        &mut self,
        key: KeyEvent,
        clipboard: &ClipboardHandle,
    ) -> Option<ReceiveAction> {
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('c') | KeyCode::Char('d'))
        {
            return Some(ReceiveAction::Quit);
        }

        match key.code {
            KeyCode::Char('y') => {
                clipboard.yank(self.address.as_str());
                self.yank_flash = Some("address copied to clipboard".into());
            }
            KeyCode::Char('q') | KeyCode::Esc => return Some(ReceiveAction::Back),
            KeyCode::Char('?') => return Some(ReceiveAction::ShowHelp),
            _ => {}
        }

        None
    }
}

// ── QR rendering ──────────────────────────────────────────────────────────

/// Encode `data` as a QR code and convert it into terminal lines using
/// half-block characters. Each output row encodes two rows of QR modules.
pub fn render_qr(data: &str) -> Vec<String> {
    let code = match QrCode::new(data.as_bytes()) {
        Ok(c) => c,
        Err(_) => return vec!["[QR encode failed]".into()],
    };

    let width = code.width();
    // `to_colors()` returns a flat `Vec<qrcode::Color>` in row-major order.
    let pixels: Vec<bool> = code
        .into_colors()
        .iter()
        .map(|&c| c == qrcode::Color::Dark)
        .collect();

    // Pad to even number of rows.
    let rows = pixels.len().div_ceil(width);
    let padded_rows = rows + (rows % 2);

    // Add one-module quiet zone column on each side.
    let qz = 1usize;
    let out_cols = width + 2 * qz;

    let mut lines = Vec::new();

    // Top quiet zone (one output row = two blank QR rows).
    lines.push(" ".repeat(out_cols));

    let mut y = 0usize;
    while y + 1 < padded_rows {
        let mut line = String::new();
        // Left quiet zone.
        line.push(' ');
        for x in 0..width {
            let top = pixel(&pixels, y, x, width, rows);
            let bot = pixel(&pixels, y + 1, x, width, rows);
            line.push(half_block(top, bot));
        }
        // Right quiet zone.
        line.push(' ');
        lines.push(line);
        y += 2;
    }

    // Bottom quiet zone.
    lines.push(" ".repeat(out_cols));

    lines
}

fn pixel(pixels: &[bool], row: usize, col: usize, width: usize, height: usize) -> bool {
    if row >= height {
        return false;
    }
    pixels.get(row * width + col).copied().unwrap_or(false)
}

/// Half-block encoding: top pixel in upper half, bottom in lower half.
///
/// | top | bot | char |
/// |-----|-----|------|
/// | 0   | 0   | ' '  |
/// | 0   | 1   | '▄'  |
/// | 1   | 0   | '▀'  |
/// | 1   | 1   | '█'  |
pub fn half_block(top: bool, bot: bool) -> char {
    match (top, bot) {
        (false, false) => ' ',
        (false, true) => '\u{2584}', // ▄
        (true, false) => '\u{2580}', // ▀
        (true, true) => '\u{2588}',  // █
    }
}

// ── Drawing ───────────────────────────────────────────────────────────────

const BITCOIN: [&str; 12] = [
    "000111111000",
    "001111111100",
    "011110101110",
    "111100000111",
    "111110110011",
    "111110000111",
    "111110110011",
    "111110110011",
    "111100000111",
    "011110101110",
    "001111111100",
    "000111111000",
];

fn coin_art(chain: ChainId) -> (Color, [&'static str; 12]) {
    match chain {
        ChainId::Bitcoin => (Color::Rgb(247, 147, 26), BITCOIN),
        ChainId::BitcoinTestnet => (Color::Rgb(155, 155, 155), BITCOIN),
        ChainId::Dogecoin => (
            Color::Rgb(196, 161, 70),
            [
                "000111111000",
                "001111111100",
                "011100001110",
                "111101110111",
                "111101111011",
                "110001111011",
                "111101111011",
                "111101110111",
                "111100001111",
                "011111111110",
                "001111111100",
                "000111111000",
            ],
        ),
        ChainId::Litecoin => (
            Color::Rgb(166, 188, 220),
            [
                "000111111000",
                "001111111100",
                "011110011110",
                "111110011111",
                "111100111111",
                "111000011111",
                "110001111111",
                "111001111111",
                "111000001111",
                "011111111110",
                "001111111100",
                "000111111000",
            ],
        ),
        ChainId::BitcoinCash => (
            Color::Rgb(101, 193, 80),
            [
                "000111111000",
                "001111111100",
                "011101011110",
                "111000001111",
                "111101100111",
                "111100001111",
                "111101100111",
                "111101100111",
                "111000001111",
                "011101011110",
                "001111111100",
                "000111111000",
            ],
        ),
        ChainId::Ethereum => (
            Color::Rgb(142, 161, 234),
            [
                "000001100000",
                "000011110000",
                "000011110000",
                "000111111000",
                "001111111100",
                "011111111110",
                "000111111000",
                "011000000110",
                "001110011100",
                "000111111000",
                "000011110000",
                "000001100000",
            ],
        ),
        ChainId::BscMainnet => (
            Color::Rgb(243, 186, 47),
            [
                "000001100000",
                "000011110000",
                "000110011000",
                "001100001100",
                "010001100010",
                "110011110011",
                "110011110011",
                "010001100010",
                "001100001100",
                "000110011000",
                "000011110000",
                "000001100000",
            ],
        ),
        ChainId::Monero => (
            Color::Rgb(255, 102, 0),
            [
                "000111111000",
                "001111111100",
                "011111111110",
                "111111111111",
                "111011110111",
                "111001100111",
                "111010010111",
                "111011110111",
                "111011110111",
                "011000000110",
                "001111111100",
                "000111111000",
            ],
        ),
        ChainId::NavCoin => (
            Color::Rgb(148, 117, 220),
            [
                "000111111000",
                "001111111100",
                "011111111110",
                "111001101111",
                "111000101111",
                "111010001111",
                "111011001111",
                "111011101111",
                "111011101111",
                "011111111110",
                "001111111100",
                "000111111000",
            ],
        ),
    }
}

fn coin_lines(chain: ChainId, scale: usize) -> Vec<Line<'static>> {
    let (color, pixels) = coin_art(chain);
    let mut lines = Vec::new();
    for y in (0..12 * scale).step_by(2) {
        let mut row = String::new();
        for x in 0..12 * scale {
            let top = pixels[y / scale].as_bytes()[x / scale] == b'1';
            let bottom = pixels[(y + 1) / scale].as_bytes()[x / scale] == b'1';
            row.push(half_block(top, bottom));
        }
        lines.push(Line::styled(
            row,
            Style::default().fg(color).bg(Color::Black),
        ));
    }
    lines
}

pub fn draw(f: &mut Frame, area: Rect, state: &mut ReceiveState) {
    let chain = state.address.chain();
    let block = Block::default()
        .title(" STINK.POCKET • Receive ")
        .borders(Borders::ALL)
        .style(Style::default().fg(Color::Cyan));
    let inner = block.inner(area);
    f.render_widget(block, area);
    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let qr_height = state.qr_lines.len() as u16;
    let qr_width = state
        .qr_lines
        .first()
        .map_or(0, |line| line.chars().count());
    let address_height = state.address.as_str().len().div_ceil(inner.width as usize) as u16;
    let info_height = address_height + 1;
    let label = format!("{} // {}", chain.display_name(), chain.ticker());
    let color = coin_art(chain).0;
    let hint = "y copy • q / Esc back";

    if usize::from(inner.width) < qr_width || inner.height < qr_height + info_height + 2 {
        let lines = vec![
            Line::styled(label, Style::default().fg(color)),
            Line::raw(state.address.as_str()),
            Line::raw("Enlarge terminal to scan QR"),
            Line::raw(hint),
        ];
        f.render_widget(
            Paragraph::new(lines)
                .alignment(Alignment::Center)
                .wrap(ratatui::widgets::Wrap { trim: false }),
            inner,
        );
        return;
    }

    let remaining = inner.height - qr_height - info_height - 2;
    let flash_height = u16::from(state.yank_flash.is_some() && remaining > 0);
    let remaining = remaining - flash_height;
    let scale = if remaining >= 12 && inner.width >= 24 {
        2
    } else if remaining >= 6 && inner.width >= 12 {
        1
    } else {
        0
    };
    let art_height = (scale * 6) as u16;
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(qr_height),
            Constraint::Length(info_height),
            Constraint::Length(art_height),
            Constraint::Length(1),
            Constraint::Length(flash_height),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .split(inner);

    let qr_lines: Vec<Line> = state
        .qr_lines
        .iter()
        .map(|l| Line::from(l.as_str()))
        .collect();
    f.render_widget(
        Paragraph::new(qr_lines)
            .style(Style::default().fg(Color::White).bg(Color::Black))
            .alignment(Alignment::Center),
        chunks[0],
    );

    let info_lines = vec![
        Line::styled(state.address.as_str(), Style::default().fg(Color::White)),
        Line::styled(
            state.deriv_path.as_str(),
            Style::default().fg(Color::DarkGray),
        ),
    ];
    f.render_widget(
        Paragraph::new(info_lines)
            .alignment(Alignment::Center)
            .wrap(ratatui::widgets::Wrap { trim: false }),
        chunks[1],
    );
    if scale > 0 {
        f.render_widget(
            Paragraph::new(coin_lines(chain, scale)).alignment(Alignment::Center),
            chunks[2],
        );
    }
    f.render_widget(
        Paragraph::new(Line::styled(label, Style::default().fg(color)))
            .alignment(Alignment::Center),
        chunks[3],
    );
    f.render_widget(
        Paragraph::new(Line::styled(
            state.yank_flash.as_deref().unwrap_or(""),
            Style::default().fg(Color::Green),
        ))
        .alignment(Alignment::Center),
        chunks[4],
    );
    f.render_widget(
        Paragraph::new(Line::styled(hint, Style::default().fg(Color::DarkGray)))
            .alignment(Alignment::Center),
        chunks[5],
    );
}

// ── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coin_art_and_receive_layout_for_all_chains() {
        use ratatui::{Terminal, backend::TestBackend};
        let chains = [
            ChainId::Bitcoin,
            ChainId::BitcoinTestnet,
            ChainId::Litecoin,
            ChainId::Dogecoin,
            ChainId::BitcoinCash,
            ChainId::NavCoin,
            ChainId::Ethereum,
            ChainId::BscMainnet,
            ChainId::Monero,
        ];
        for chain in chains {
            let (_, pixels) = coin_art(chain);
            assert!(
                pixels
                    .iter()
                    .all(|row| row.len() == 12 && row.bytes().all(|b| b == b'0' || b == b'1'))
            );
            for (width, height) in [(100, 50), (42, 30), (38, 22), (20, 12), (2, 2)] {
                let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
                let mut state = ReceiveState::new(
                    Address::new("synthetic-test-address", chain),
                    "m/0/0".into(),
                );
                terminal.draw(|f| draw(f, f.area(), &mut state)).unwrap();
                if width >= 38 {
                    let buffer = terminal.backend().buffer();
                    let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
                    assert!(text.contains(chain.ticker()), "{chain:?} {width}x{height}");
                    assert!(text.contains("y copy"), "{chain:?} {width}x{height}");
                }
            }
            assert_eq!(coin_lines(chain, 1).len(), 6);
            assert_eq!(coin_lines(chain, 2).len(), 12);
        }
    }

    #[test]
    fn half_block_all_cases() {
        assert_eq!(half_block(false, false), ' ');
        assert_eq!(half_block(false, true), '\u{2584}');
        assert_eq!(half_block(true, false), '\u{2580}');
        assert_eq!(half_block(true, true), '\u{2588}');
    }

    #[test]
    fn qr_render_cell_count_for_known_input() {
        // A known short address — QR version depends on content length.
        let addr = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";
        let lines = render_qr(addr);
        // QR must produce at least one row and each row must be non-empty.
        assert!(!lines.is_empty(), "expected non-empty QR");
        assert!(!lines[0].is_empty(), "first QR row must be non-empty");
        // All rows have the same char-count (the QR is square + quiet zone).
        let widths: Vec<usize> = lines.iter().map(|l| l.chars().count()).collect();
        let first_w = widths[0];
        assert!(
            widths.iter().all(|&w| w == first_w),
            "QR rows have inconsistent widths: {widths:?}"
        );
    }

    #[test]
    fn qr_render_produces_half_block_chars() {
        let addr = "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4";
        let lines = render_qr(addr);
        let all: String = lines.join("");
        let half_blocks = [' ', '\u{2584}', '\u{2580}', '\u{2588}'];
        for ch in all.chars() {
            assert!(
                half_blocks.contains(&ch),
                "unexpected char U+{:04X} in QR output",
                ch as u32
            );
        }
    }
}
