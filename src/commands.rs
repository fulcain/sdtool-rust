use crate::error::{AppError, AppResult};
use crate::focus::ensure_game_focus;
use crate::input::{self, release_modifiers, send, type_text};
use crate::settings::Settings;
use std::sync::mpsc;
use std::thread;

#[derive(Debug, Clone)]
pub enum Action {
    Send(String),
    SendKey(String),
    SendString(String),
    Delay(u64),
    Required(Vec<String>),
}

#[derive(Debug, Clone)]
pub enum CommandStatus {
    InProgress,
    Completed,
    Failed(String),
}

pub fn execute_actions(
    actions: &[Action],
    settings: &Settings,
    status_tx: mpsc::Sender<CommandStatus>,
) -> AppResult<()> {
    let tx = status_tx;
    tx.send(CommandStatus::InProgress).ok();

    let result = (|| -> AppResult<()> {
        for action in actions {
            match action {
                Action::Required(required) => {
                    for key in required {
                        if !settings.contains(key) {
                            let msg = format!("Setting required: {}", key);
                            tx.send(CommandStatus::Failed(msg.clone())).ok();
                            return Err(AppError::other(msg));
                        }
                    }
                }
                Action::Send(command) => {
                    let sanitized = sanitize_command(command);
                    execute_send(&sanitized)?;
                }
                Action::SendKey(key) => {
                    execute_send_key(key)?;
                }
                Action::SendString(text) => {
                    let sanitized = sanitize_command(text);
                    execute_send_string(&sanitized)?;
                }
                Action::Delay(ms) => {
                    std::thread::sleep(std::time::Duration::from_millis(*ms));
                }
            }
        }
        Ok(())
    })();

    match result {
        Ok(()) => { tx.send(CommandStatus::Completed).ok(); }
        Err(_) => {}
    }
    result
}

fn execute_send(command: &str) -> AppResult<()> {
    ensure_game_focus();
    native_paste(command)
}

fn execute_send_key(key: &str) -> AppResult<()> {
    ensure_game_focus();
    match key.to_uppercase().as_str() {
        "F1" => input::tap_f1().map(|_| ()),
        _ => Err(AppError::other(format!("Unsupported send key: {}", key))),
    }
}

fn execute_send_string(text: &str) -> AppResult<()> {
    ensure_game_focus();
    type_text(text).map(|_| ())
}

fn native_paste(text: &str) -> AppResult<()> {
    release_modifiers()?;
    std::thread::sleep(std::time::Duration::from_millis(5));

    send(&[(input::SCAN_T, true)])?;
    std::thread::sleep(std::time::Duration::from_millis(20));
    send(&[(input::SCAN_T, false)])?;

    crate::clipboard::set_clipboard_text(text)?;
    std::thread::sleep(std::time::Duration::from_millis(60));

    send(&[(input::SCAN_LEFT_CTRL, true)])?;
    std::thread::sleep(std::time::Duration::from_millis(10));
    send(&[(input::SCAN_V, true)])?;
    std::thread::sleep(std::time::Duration::from_millis(10));
    send(&[(input::SCAN_V, false)])?;
    std::thread::sleep(std::time::Duration::from_millis(10));
    send(&[(input::SCAN_LEFT_CTRL, false)])?;
    std::thread::sleep(std::time::Duration::from_millis(70));

    send(&[(input::SCAN_ENTER, true)])?;
    std::thread::sleep(std::time::Duration::from_millis(20));
    send(&[(input::SCAN_ENTER, false)])?;

    Ok(())
}

fn sanitize_command(s: &str) -> String {
    let s: String = s.chars().filter(|c| {
        matches!(c, '\n' | '\t' | '\r') || !c.is_control()
    }).collect();
    let s = s.trim();
    if s.len() > 10000 {
        s[..10000].to_string()
    } else {
        s.to_string()
    }
}

pub fn execute_actions_async(
    actions: Vec<Action>,
    settings: Settings,
    status_tx: mpsc::Sender<CommandStatus>,
) {
    thread::spawn(move || {
        let _ = execute_actions(&actions, &settings, status_tx);
    });
}
