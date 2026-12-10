use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use hodl_wallet::{WalletMeta, keyring, meta, storage};
use ratatui::Terminal;
use ratatui::backend::Backend;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};

use crate::onboarding::OnboardingMode;

pub enum Action {
    Unlock(String),
    Onboard(OnboardingMode, String),
    Quit,
}

enum Input<T> {
    Value(T),
    Back,
    Quit,
}

const MAIN: &[&str] = &[
    "UNLOCK WALLET",
    "CREATE NEW WALLET",
    "RESTORE WALLET",
    "MANAGE WALLETS",
    "QUIT",
];

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 48
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn absent(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(false),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(true),
        Err(e) => Err(e.into()),
    }
}

fn new_name(root: &Path, name: &str) -> Result<()> {
    ensure!(
        valid_name(name),
        "Use 1–48 letters, numbers, hyphens or underscores."
    );
    ensure!(
        absent(&storage::vault_path(root, name))?,
        "Wallet name already exists."
    );
    ensure!(
        absent(&meta::meta_path(root, name))?,
        "Metadata already exists for this name."
    );
    ensure!(
        absent(&root.join("cache").join(name))?,
        "Old cache exists for this name; choose another."
    );
    Ok(())
}

fn existing_wallet(root: &Path, name: &str) -> Result<()> {
    ensure!(valid_name(name), "Unsupported wallet name; no change made.");
    ensure!(
        fs::symlink_metadata(storage::vault_path(root, name))?.is_file(),
        "Not a regular vault file."
    );
    let sidecar = meta::meta_path(root, name);
    if !absent(&sidecar)? {
        ensure!(
            fs::symlink_metadata(sidecar)?.is_file(),
            "Not a regular metadata file."
        );
    }
    Ok(())
}

fn cleanup(root: &Path, name: &str) -> String {
    let sidecar = fs::remove_file(meta::meta_path(root, name));
    let cache = fs::remove_dir_all(root.join("cache").join(name));
    if [sidecar, cache]
        .iter()
        .any(|r| matches!(r, Err(e) if e.kind() != ErrorKind::NotFound))
    {
        " (old metadata/cache cleanup incomplete)".into()
    } else {
        String::new()
    }
}

fn rename_wallet(root: &Path, old: &str, new: &str) -> Result<String> {
    existing_wallet(root, old)?;
    new_name(root, new)?;
    ensure!(
        !WalletMeta::load(root, old)?.keyring,
        "Disable keyring auto-unlock before renaming."
    );
    let from = storage::vault_path(root, old);
    let to = storage::vault_path(root, new);
    let from_meta = meta::meta_path(root, old);
    let to_meta = meta::meta_path(root, new);
    let copied_meta = !absent(&from_meta)?;
    fs::hard_link(&from, &to).context("Rename could not create the new vault name")?;
    if copied_meta && let Err(e) = fs::hard_link(&from_meta, &to_meta) {
        let _ = fs::remove_file(&to);
        return Err(e).context("Could not copy wallet metadata");
    }
    if let Err(e) = fs::remove_file(&from) {
        let _ = fs::remove_file(&to);
        if copied_meta {
            let _ = fs::remove_file(&to_meta);
        }
        return Err(e).context("Could not remove old wallet name");
    }
    Ok(format!("Renamed {old} to {new}{}", cleanup(root, old)))
}

fn remove_wallet(root: &Path, name: &str, confirmation: &str) -> Result<String> {
    existing_wallet(root, name)?;
    ensure!(
        confirmation == format!("DELETE {name}"),
        "Confirmation did not match. Nothing removed."
    );
    if WalletMeta::load(root, name)?.keyring {
        keyring::delete_password(name)
            .context("Could not remove keyring credential; vault retained")?;
    }
    fs::remove_file(storage::vault_path(root, name)).context("Could not remove vault")?;
    Ok(format!("Removed {name}{}", cleanup(root, name)))
}

fn disable_keyring(root: &Path, name: &str) -> Result<()> {
    existing_wallet(root, name)?;
    let mut info = WalletMeta::load(root, name)?;
    if info.keyring {
        keyring::delete_password(name)?;
        info.keyring = false;
        info.save(root, name)?;
    }
    Ok(())
}

fn quit_key(k: KeyEvent) -> bool {
    k.modifiers.contains(KeyModifiers::CONTROL) && matches!(k.code, KeyCode::Char('c' | 'd'))
}

fn next_key() -> Result<KeyEvent> {
    loop {
        if let Event::Key(k) = event::read()?
            && k.kind == KeyEventKind::Press
        {
            return Ok(k);
        }
        // Resize redraws the current screen.
        else if !event::poll(std::time::Duration::ZERO)? {
            return Ok(KeyEvent::new(KeyCode::Null, KeyModifiers::NONE));
        }
    }
}

fn choose<B: Backend>(
    terminal: &mut Terminal<B>,
    title: &str,
    options: &[&str],
    message: &str,
) -> Result<Input<usize>>
where
    B::Error: Send + Sync + 'static,
{
    let mut state = ListState::default().with_selected(Some(0));
    loop {
        terminal.draw(|f| {
            let frame = Block::default()
                .title(format!(" STINK.POCKET // {title} "))
                .borders(Borders::ALL)
                .style(Style::default().fg(Color::Cyan));
            let inner = frame.inner(f.area());
            f.render_widget(frame, f.area());
            let chunks = Layout::vertical([
                Constraint::Min(1),
                Constraint::Length(3),
                Constraint::Length(1),
            ])
            .split(inner);
            let items = options
                .iter()
                .map(|s| ListItem::new(*s).style(Style::default().fg(Color::White)));
            let list = List::new(items).highlight_symbol(" > ").highlight_style(
                Style::default()
                    .fg(Color::LightGreen)
                    .add_modifier(Modifier::BOLD),
            );
            f.render_stateful_widget(list, chunks[0], &mut state);
            f.render_widget(
                Paragraph::new(message)
                    .wrap(Wrap { trim: true })
                    .style(Style::default().fg(Color::Yellow)),
                chunks[1],
            );
            f.render_widget(
                Paragraph::new("up/down or j/k • Enter select • Esc back")
                    .style(Style::default().fg(Color::Gray)),
                chunks[2],
            );
        })?;
        let k = next_key()?;
        if quit_key(k) {
            return Ok(Input::Quit);
        }
        let selected = state.selected().unwrap_or(0);
        match k.code {
            KeyCode::Esc => return Ok(Input::Back),
            KeyCode::Up | KeyCode::Char('k') => state.select(Some(selected.saturating_sub(1))),
            KeyCode::Down | KeyCode::Char('j') => {
                state.select(Some((selected + 1).min(options.len().saturating_sub(1))))
            }
            KeyCode::Enter if !options.is_empty() => return Ok(Input::Value(selected)),
            _ => {}
        }
    }
}

fn prompt<B: Backend>(
    terminal: &mut Terminal<B>,
    title: &str,
    instruction: &str,
) -> Result<Input<String>>
where
    B::Error: Send + Sync + 'static,
{
    let mut value = String::new();
    loop {
        terminal.draw(|f| {
            let frame = Block::default()
                .title(format!(" STINK.POCKET // {title} "))
                .borders(Borders::ALL)
                .style(Style::default().fg(Color::Cyan));
            let inner = frame.inner(f.area());
            f.render_widget(frame, f.area());
            let chunks = Layout::vertical([
                Constraint::Min(1),
                Constraint::Length(3),
                Constraint::Length(1),
            ])
            .split(inner);
            f.render_widget(
                Paragraph::new(instruction)
                    .style(Style::default().fg(Color::Yellow))
                    .wrap(Wrap { trim: true }),
                chunks[0],
            );
            f.render_widget(
                Paragraph::new(format!("> {value}"))
                    .style(Style::default().fg(Color::White))
                    .block(Block::default().borders(Borders::ALL)),
                chunks[1],
            );
            f.render_widget(
                Paragraph::new("Enter confirm • Esc cancel")
                    .style(Style::default().fg(Color::Gray)),
                chunks[2],
            );
        })?;
        let k = next_key()?;
        if quit_key(k) {
            return Ok(Input::Quit);
        }
        match k.code {
            KeyCode::Esc => return Ok(Input::Back),
            KeyCode::Enter => return Ok(Input::Value(value)),
            KeyCode::Backspace => {
                value.pop();
            }
            KeyCode::Char(c)
                if c.is_ascii()
                    && !c.is_ascii_control()
                    && value.len() < 80
                    && !k
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                value.push(c)
            }
            _ => {}
        }
    }
}

fn wallets<B: Backend>(
    terminal: &mut Terminal<B>,
    root: &Path,
    title: &str,
) -> Result<Input<String>>
where
    B::Error: Send + Sync + 'static,
{
    let names = storage::list_wallets(root)?;
    let labels: Vec<_> = names.iter().map(String::as_str).collect();
    let hint = if names.is_empty() {
        "No wallets yet. Press Esc to create or restore one."
    } else {
        ""
    };
    Ok(match choose(terminal, title, &labels, hint)? {
        Input::Value(i) => Input::Value(names[i].clone()),
        Input::Back => Input::Back,
        Input::Quit => Input::Quit,
    })
}

pub fn event_loop<B: Backend>(terminal: &mut Terminal<B>, root: &Path) -> Result<Action>
where
    B::Error: Send + Sync + 'static,
{
    let mut message = String::new();
    loop {
        match choose(terminal, "WALLET MANAGER", MAIN, &message)? {
            Input::Quit | Input::Back | Input::Value(4) => return Ok(Action::Quit),
            Input::Value(0) => match wallets(terminal, root, "UNLOCK WALLET")? {
                Input::Value(name) => return Ok(Action::Unlock(name)),
                Input::Back => {}
                Input::Quit => return Ok(Action::Quit),
            },
            Input::Value(i @ (1 | 2)) => {
                let mode = if i == 1 {
                    OnboardingMode::Create
                } else {
                    OnboardingMode::Restore
                };
                match prompt(
                    terminal,
                    MAIN[i],
                    "Choose a unique wallet name: 1–48 letters, numbers, hyphens or underscores.",
                )? {
                    Input::Value(name) => match new_name(root, &name) {
                        Ok(()) => return Ok(Action::Onboard(mode, name)),
                        Err(e) => message = e.to_string(),
                    },
                    Input::Back => {}
                    Input::Quit => return Ok(Action::Quit),
                }
            }
            Input::Value(3) => {
                let name = match wallets(terminal, root, "MANAGE WALLETS")? {
                    Input::Value(name) => name,
                    Input::Back => continue,
                    Input::Quit => return Ok(Action::Quit),
                };
                let title = format!("MANAGE // {name}");
                match choose(
                    terminal,
                    &title,
                    &[
                        "UNLOCK",
                        "RENAME",
                        "REMOVE",
                        "DISABLE KEYRING AUTO-UNLOCK",
                        "BACK",
                    ],
                    "Close other sessions using this wallet before making changes.",
                )? {
                    Input::Value(0) => return Ok(Action::Unlock(name)),
                    Input::Value(1) => match prompt(
                        terminal,
                        "RENAME WALLET",
                        "Close other sessions. Enter the new unique name. Scan cache will be rebuilt.",
                    )? {
                        Input::Value(new) => {
                            message =
                                rename_wallet(root, &name, &new).unwrap_or_else(|e| e.to_string())
                        }
                        Input::Back => {}
                        Input::Quit => return Ok(Action::Quit),
                    },
                    Input::Value(2) => {
                        let warning = format!(
                            "PERMANENTLY DELETE local vault {name}? Without its recovery phrase (and any BIP-39 passphrase), funds may be lost forever. Close other sessions. Type DELETE {name} exactly."
                        );
                        match prompt(terminal, "REMOVE WALLET", &warning)? {
                            Input::Value(confirmation) => {
                                message = remove_wallet(root, &name, &confirmation)
                                    .unwrap_or_else(|e| e.to_string())
                            }
                            Input::Back => {}
                            Input::Quit => return Ok(Action::Quit),
                        }
                    }
                    Input::Value(3) => match choose(
                        terminal,
                        "DISABLE AUTO-UNLOCK",
                        &["CANCEL", "DISABLE"],
                        "Make sure you know the vault password before removing its saved credential.",
                    )? {
                        Input::Value(1) => {
                            message = disable_keyring(root, &name)
                                .map(|_| format!("Auto-unlock disabled for {name}"))
                                .unwrap_or_else(|e| e.to_string())
                        }
                        Input::Quit => return Ok(Action::Quit),
                        _ => {}
                    },
                    Input::Quit => return Ok(Action::Quit),
                    _ => {}
                }
            }
            _ => bail!("Invalid manager selection"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_safe_and_collision_free() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for bad in ["", ".", "..", "../reserve", "a/b", "a b", "a.vault", "x\\y"] {
            assert!(new_name(root, bad).is_err());
        }
        assert!(new_name(root, "reserve-2").is_ok());
        storage::ensure_wallets_dir(root).unwrap();
        fs::write(storage::vault_path(root, "reserve"), b"dummy").unwrap();
        assert!(new_name(root, "reserve").is_err());
        WalletMeta::default().save(root, "stale").unwrap();
        assert!(new_name(root, "stale").is_err());
    }

    #[test]
    fn rename_and_remove_only_touch_selected_wallet() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        storage::ensure_wallets_dir(root).unwrap();
        fs::write(storage::vault_path(root, "old"), b"encrypted fixture").unwrap();
        fs::write(storage::vault_path(root, "reserve"), b"other fixture").unwrap();
        WalletMeta::default().save(root, "old").unwrap();
        assert!(rename_wallet(root, "old", "reserve").is_err());
        assert!(rename_wallet(root, "old", "new").is_ok());
        assert_eq!(
            fs::read(storage::vault_path(root, "new")).unwrap(),
            b"encrypted fixture"
        );
        assert!(meta::meta_path(root, "new").is_file());
        assert!(!storage::vault_path(root, "old").exists());
        assert!(remove_wallet(root, "new", "DELETE old").is_err());
        assert!(storage::vault_path(root, "new").exists());
        assert!(remove_wallet(root, "new", "DELETE new").is_ok());
        assert_eq!(storage::list_wallets(root).unwrap(), vec!["reserve"]);
        assert_eq!(
            fs::read(storage::vault_path(root, "reserve")).unwrap(),
            b"other fixture"
        );
    }

    #[test]
    fn renamed_encrypted_wallet_still_unlocks() {
        use hodl_wallet::{Wallet, vault::KdfParams};
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let phrase = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
        Wallet::create(
            root,
            "fixture",
            phrase,
            "",
            b"test-password",
            KdfParams::testing(),
        )
        .unwrap();
        rename_wallet(root, "fixture", "renamed").unwrap();
        let wallet = Wallet::open(root, "renamed").unwrap();
        assert!(wallet.unlock(b"test-password").is_ok());
        assert!(wallet.unlock(b"wrong").is_err());
    }

    #[test]
    fn keyring_wallet_cannot_be_renamed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        storage::ensure_wallets_dir(root).unwrap();
        fs::write(storage::vault_path(root, "old"), b"fixture").unwrap();
        WalletMeta { keyring: true }.save(root, "old").unwrap();
        assert!(rename_wallet(root, "old", "new").is_err());
        assert!(storage::vault_path(root, "old").is_file());
    }
}
