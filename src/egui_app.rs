use crate::commands::{self, CommandStatus};
use crate::backup_io;
use crate::error::AppResult;
use crate::focus;
use crate::hotkey_service::{HotkeyEvent, HotkeyService};
use crate::hotkeys;
use crate::menu_model::{self, Action, MenuItem, MenuItemKind};
use crate::settings::{Keybinds, Settings, Sib, WindowState};
use crate::update_check;
use eframe::egui::{self, Align, Align2, Color32, CornerRadius, Frame, Key, Layout, Margin, RichText, Stroke, Vec2};
use eframe::{App, CreationContext};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

const BG: Color32 = Color32::from_rgb(19, 22, 27);
const PANEL: Color32 = Color32::from_rgb(27, 31, 38);
const ROW: Color32 = Color32::from_rgb(34, 39, 47);
const ROW_HOVER: Color32 = Color32::from_rgb(44, 49, 57);
const GOLD: Color32 = Color32::from_rgb(218, 173, 62);
const GOLD_LIGHT: Color32 = Color32::from_rgb(255, 218, 112);
const GOLD_DARK: Color32 = Color32::from_rgb(66, 52, 25);
const TEXT: Color32 = Color32::from_rgb(242, 240, 231);
const MUTED: Color32 = Color32::from_rgb(157, 162, 170);

fn menu_item_icon(item: &MenuItem) -> ferricons::Icon {
    use ferricons::icons;

    let name = item.icon.as_str();
    if name.contains("eye-slash") || name.contains("toggle-off") { return icons::EYE_OFF; }
    if name.contains("eye") || name.contains("toggle-on") { return icons::EYE; }
    if name.contains("car") { return icons::CAR; }
    if name.contains("user") || name.contains("person") { return icons::USER; }
    if name.contains("handcuff") || name.contains("shield") { return icons::SHIELD; }
    if name.contains("traffic") || name.contains("road") || name.contains("barrier") { return icons::ROUTE; }
    if name.contains("wine") { return icons::WINE; }
    if name.contains("link") { return icons::LINK; }
    if name.contains("radio") || name.contains("walkie") || name.contains("microphone") { return icons::RADIO; }
    if name.contains("terminal") { return icons::LIST; }
    if name.contains("helicopter") || name.contains("plane") { return icons::PLANE; }
    if name.contains("keyboard") { return icons::KEYBOARD; }
    if name.contains("gear") || name.contains("cog") { return icons::SETTINGS; }
    if name.contains("file-import") { return icons::FOLDER; }
    if name.contains("file-export") { return icons::SAVE; }
    if name.contains("sliders") { return icons::SLIDERS; }
    if name.contains("info") { return icons::INFO; }
    if name.contains("thumbtack") || name.contains("pin") { return icons::PIN; }
    if name.contains("bullhorn") { return icons::MEGAPHONE; }
    if name.contains("location") || name.contains("map") { return icons::MAP_PIN; }
    if name.contains("medical") || name.contains("hospital") || name.contains("heart") { return icons::HEART_PULSE; }
    if name.contains("wrench") || name.contains("screwdriver") { return icons::WRENCH; }
    if name.contains("trash") { return icons::TRASH; }
    if name.contains("check") { return icons::CHECK; }
    if name.contains("plus") || name.contains("add") { return icons::PLUS; }
    if name.contains("ticket") { return icons::TICKET; }
    if name.contains("clock") { return icons::CLOCK; }
    if name.contains("crosshair") || name.contains("crosshairs") { return icons::CROSSHAIR; }
    if name.contains("gauge") { return icons::GAUGE; }
    if name.contains("palette") || name.contains("spray") || name.contains("paint") { return icons::PALETTE; }
    if name.contains("edit") || name.contains("pen") { return icons::EDIT; }
    if name.contains("lock") { return icons::LOCK; }
    if name.contains("briefcase") || name.contains("suitcase") { return icons::BRIEFCASE; }
    if name.contains("truck") { return icons::TRUCK; }
    if name.contains("arrow-left") || item.name == "Back to previous menu" { return icons::ARROW_LEFT; }

    match &item.kind {
        MenuItemKind::Submenu(_) => icons::GRID,
        MenuItemKind::Action(_) => icons::PLAY,
        MenuItemKind::Setting { .. } => icons::SLIDERS,
        MenuItemKind::Toggle { .. } => icons::EYE,
        MenuItemKind::Colours { .. } => icons::PALETTE,
        MenuItemKind::Locations { .. } => icons::MAP_PIN,
    }
}

enum Popup {
    Input { title: String, setting: String, value: String },
    Keybind { id: String, modifier: String, key: String },
    AddKeybind { name: String, command: String },
    EditKeybind { id: String, name: String, command: String },
    DeleteKeybind { id: String, is_builtin: bool },
    AddDepartmentRadio { name: String, command: String },
    EditDepartmentRadio { id: String, name: String, command: String },
    DeleteDepartmentRadio { id: String, is_builtin: bool },
    About,
}

enum PopupResult {
    SaveInput(String, String),
    SaveKeybind(String, String),
    SaveNewKeybind { name: String, command: String },
    SaveEditedKeybind { id: String, name: String, command: String },
    DeleteKeybind { id: String, is_builtin: bool },
    SaveNewDepartmentRadio { name: String, command: String },
    SaveEditedDepartmentRadio { id: String, name: String, command: String },
    DeleteDepartmentRadio { id: String, is_builtin: bool },
}

pub struct SdToolApp {
    settings: Settings,
    keybinds: Keybinds,
    _sib: Sib,
    window_state: WindowState,
    menu_model: menu_model::MenuModel,
    menu_stack: Vec<Vec<MenuItem>>,
    menu_path: Vec<String>,
    current_index: usize,
    focus_selected_item: bool,
    scroll_to_selected: bool,
    in_progress: bool,
    status: String,
    status_tx: Sender<CommandStatus>,
    status_rx: Receiver<CommandStatus>,
    hotkey_tx: Sender<HotkeyEvent>,
    hotkey_rx: Receiver<HotkeyEvent>,
    hotkeys: HotkeyService,
    popup: Option<Popup>,
    icon_applied: bool,
    applied_always_on_top: bool,
    update_rx: Receiver<Option<String>>,
    available_update: Option<String>,
    update_notice_dismissed: bool,
    logo: egui::TextureHandle,
}

impl SdToolApp {
    pub fn new(settings: Settings, keybinds: Keybinds, sib: Sib, window_state: WindowState, cc: &CreationContext<'_>) -> Self {
        configure_theme(&cc.egui_ctx);
        let (status_tx, status_rx) = mpsc::channel();
        let (hotkey_tx, hotkey_rx) = mpsc::channel();
        let logo_pixels = image::load_from_memory(include_bytes!("../LSSD.png"))
            .expect("the bundled LSSD logo must be a valid PNG")
            .to_rgba8();
        let logo = cc.egui_ctx.load_texture(
            "LSSD logo",
            egui::ColorImage::from_rgba_unmultiplied(
                [logo_pixels.width() as usize, logo_pixels.height() as usize],
                logo_pixels.as_raw(),
            ),
            egui::TextureOptions::LINEAR,
        );
        let (hotkeys, status) = HotkeyService::start(keybinds.clone(), settings.clone(), hotkey_tx.clone());
        let menu_model = menu_model::MenuModel::generate(&settings, &keybinds);
        let applied_always_on_top = settings.get_bool_or("always_on_top", true);
        let update_rx = update_check::start();
        Self {
            settings, keybinds, _sib: sib, window_state, menu_model,
            menu_stack: Vec::new(), menu_path: Vec::new(), current_index: 0,
            focus_selected_item: false, scroll_to_selected: true,
            in_progress: false, status, status_tx, status_rx,
            hotkey_tx, hotkey_rx, hotkeys, popup: None, icon_applied: false,
            applied_always_on_top, update_rx, available_update: None,
            update_notice_dismissed: false, logo,
        }
    }

    fn current_menu(&self) -> Vec<MenuItem> {
        let mut menu = self.menu_stack.last().cloned().unwrap_or_else(|| self.menu_model.top_level.clone());
        if !self.menu_stack.is_empty() {
            menu.insert(0, MenuItem::action("", "Back to previous menu", vec![Action::NavigateBack]));
        }
        menu
    }

    fn go_back(&mut self) {
        if self.menu_stack.pop().is_some() {
            self.menu_path.pop();
            self.current_index = 0;
            self.scroll_to_selected = true;
        }
    }

    fn refresh_menu(&mut self) {
        self.menu_model = menu_model::MenuModel::generate(&self.settings, &self.keybinds);
        self.menu_stack.clear();
        self.menu_path.clear();
        self.current_index = 0;
        self.scroll_to_selected = true;
    }

    // Rebuild the menu map after a visibility toggle but stay inside
    // Settings > Main Menu Items, like the original app.
    fn refresh_menu_in_place(&mut self) {
        self.menu_model = menu_model::MenuModel::generate(&self.settings, &self.keybinds);
        let settings_menu = self.menu_model.top_level.iter()
            .find(|item| item.name == "Settings")
            .and_then(|item| match &item.kind {
                MenuItemKind::Submenu(children) => Some(children.clone()),
                _ => None,
            });
        let visibility_menu = settings_menu.as_ref()
            .and_then(|children| children.iter().find(|item| item.name == "Main Menu Items"))
            .and_then(|item| match &item.kind {
                MenuItemKind::Submenu(children) => Some(children.clone()),
                _ => None,
            });
        if let (Some(settings_menu), Some(visibility_menu)) = (settings_menu, visibility_menu) {
            self.menu_stack = vec![settings_menu, visibility_menu];
            self.menu_path = vec!["Settings".to_string(), "Main Menu Items".to_string()];
            let count = self.current_menu().len();
            if count > 0 {
                self.current_index = self.current_index.min(count - 1);
            } else {
                self.current_index = 0;
            }
        } else {
            self.menu_stack.clear();
            self.menu_path.clear();
            self.current_index = 0;
        }
        self.scroll_to_selected = true;
    }

    fn save_settings(&mut self) {
        match self.settings.save() {
            Ok(()) => self.status = "Settings saved".to_string(),
            Err(error) => self.status = format!("Could not save settings: {error}"),
        }
    }

    fn restart_hotkeys(&mut self) {
        self.status = self.hotkeys.restart(self.keybinds.clone(), self.settings.clone(), self.hotkey_tx.clone());
    }

    fn activate_current(&mut self) {
        if self.in_progress { return; }
        let menu = self.current_menu();
        let Some(item) = menu.get(self.current_index).cloned() else { return; };
        match item.kind {
            MenuItemKind::Submenu(children) => {
                self.menu_path.push(item.name);
                self.menu_stack.push(children);
                self.current_index = 0;
                self.scroll_to_selected = true;
            }
            MenuItemKind::Action(actions) => self.run_menu_actions(actions),
            MenuItemKind::Setting { setting } => {
                self.popup = Some(Popup::Input {
                    title: format!("Set {}", item.name),
                    value: self.settings.get_str(&setting), setting,
                });
            }
            MenuItemKind::Toggle { setting } => {
                let enabled = !self.settings.get_bool(&setting);
                self.settings.insert(setting, serde_json::Value::Bool(enabled));
                self.save_settings();
                self.refresh_menu();
            }
            MenuItemKind::Colours { setting } => self.open_choice_menu(&setting, &[
                "Black", "White", "Grey", "Red", "Blue", "Green", "Orange", "Yellow", "Purple", "Pink", "Chrome",
            ]),
            MenuItemKind::Locations { setting } => self.open_choice_menu(&setting, &[
                "Senora Freeway", "Great Ocean Highway", "Los Santos Freeway", "Route 68", "Union Road",
                "East Joshua Road", "Joshua Road", "Senora Way", "Senora Road",
            ]),
        }
    }

    fn open_choice_menu(&mut self, setting: &str, options: &[&str]) {
        let children = options.iter().map(|value| MenuItem::action(
            "", *value,
            vec![Action::SetSetting { setting: setting.to_string(), value: (*value).to_string() }, Action::NavigateBack],
        )).collect();
        self.menu_stack.push(children);
        self.menu_path.push("Choose value".to_string());
        self.current_index = 0;
        self.scroll_to_selected = true;
    }

    fn run_menu_actions(&mut self, actions: Vec<Action>) {
        let mut command_actions = Vec::new();
        let mut settings_changed = false;
        let mut navigate_back = false;
        for action in actions {
            match action {
                Action::Send(text) => command_actions.push(commands::Action::Send(text)),
                Action::SendKey(key) => command_actions.push(commands::Action::SendKey(key)),
                Action::SendString(text) => command_actions.push(commands::Action::SendString(text)),
                Action::Delay(ms) => command_actions.push(commands::Action::Delay(ms)),
                Action::Required(keys) => command_actions.push(commands::Action::Required(keys)),
                Action::SetSetting { setting, value } => {
                    self.settings.insert(setting, serde_json::Value::String(value));
                    settings_changed = true;
                }
                Action::NavigateBack => navigate_back = true,
                Action::Keybind { keybind_id } => {
                    let binding = self.keybinds.get(&keybind_id).and_then(|v| v.as_deref()).unwrap_or("");
                    let (modifier, key) = binding.rsplit_once('+').unwrap_or(("", binding));
                    self.popup = Some(Popup::Keybind { id: keybind_id, modifier: modifier.to_string(), key: key.to_string() });
                    break;
                }
                Action::EditKeybind { keybind_id } => {
                    let custom = self.settings.get("custom_keybinds").and_then(|value| value.as_array())
                        .and_then(|items| items.iter().find(|item| item.get("id").and_then(|value| value.as_str()) == Some(keybind_id.as_str())));
                    if let Some(custom) = custom {
                        self.popup = Some(Popup::EditKeybind {
                            id: keybind_id,
                            name: custom.get("name").and_then(|value| value.as_str()).unwrap_or("").to_string(),
                            command: custom.get("command").and_then(|value| value.as_str()).unwrap_or("").to_string(),
                        });
                    } else {
                        self.status = "Custom keybind was not found".to_string();
                    }
                    break;
                }
                Action::AddKeybind => {
                    self.popup = Some(Popup::AddKeybind { name: String::new(), command: String::new() });
                    break;
                }
                Action::SettingsImportExport { action } => {
                    self.import_export_settings(&action);
                    break;
                }
                Action::About => {
                    self.popup = Some(Popup::About);
                    break;
                }
                Action::DeleteKeybind { keybind_id, is_builtin } => {
                    self.popup = Some(Popup::DeleteKeybind { id: keybind_id, is_builtin });
                    break;
                }
                Action::AddDepartmentRadio => {
                    self.popup = Some(Popup::AddDepartmentRadio { name: String::new(), command: String::new() });
                    break;
                }
                Action::EditDepartmentRadio { call_id, .. } => {
                    match menu_model::department_radio_current(&self.settings, &call_id) {
                        Some((name, command)) => self.popup = Some(Popup::EditDepartmentRadio { id: call_id, name, command }),
                        None => self.status = "Department radio item was not found".to_string(),
                    }
                    break;
                }
                Action::DeleteDepartmentRadio { call_id, is_builtin } => {
                    self.popup = Some(Popup::DeleteDepartmentRadio { id: call_id, is_builtin });
                    break;
                }
                Action::ToggleSetting { setting } => {
                    let enabled = !self.settings.get_bool_or(&setting, setting == "always_on_top");
                    self.settings.insert(setting, serde_json::Value::Bool(enabled));
                    settings_changed = true;
                }
                Action::ToggleMenu { key } => {
                    let enabled = menu_model::menu_enabled(&self.settings, &key);
                    let visibility = self.settings.inner
                        .entry("menu_visibility".to_string())
                        .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
                    if !visibility.is_object() {
                        *visibility = serde_json::Value::Object(serde_json::Map::new());
                    }
                    visibility.as_object_mut().unwrap().insert(key.clone(), serde_json::Value::Bool(!enabled));
                    self.save_settings();
                    self.refresh_menu_in_place();
                    self.status = format!("{} {}", key, if !enabled { "enabled" } else { "disabled" });
                    break;
                }
                _ => {}
            }
        }
        if self.popup.is_some() { return; }
        if settings_changed {
            self.save_settings();
            self.refresh_menu();
            self.restart_hotkeys();
        }
        if navigate_back { self.go_back(); }
        if !command_actions.is_empty() { self.execute(command_actions); }
    }

    fn execute(&mut self, actions: Vec<commands::Action>) {
        if self.in_progress { return; }
        self.in_progress = true;
        self.status = "Running command…".to_string();
        commands::execute_actions_async(actions, self.settings.clone(), self.status_tx.clone());
    }

    fn run_command(&mut self, command: String) {
        self.execute(vec![commands::Action::Send(command)]);
    }

    fn import_export_settings(&mut self, action: &str) {
        if action == "export" {
            let path = rfd::FileDialog::new()
                .add_filter("SD Tool backup", &["json"])
                .set_file_name("sdtool settings.json")
                .save_file();
            if let Some(path) = path {
                self.status = match backup_io::save_backup(&path) {
                    Ok(()) => format!("Settings backup saved to {}", path.display()),
                    Err(error) => format!("Could not save settings backup: {error}"),
                };
            }
            return;
        }

        if action == "import" {
            let path = rfd::FileDialog::new()
                .add_filter("SD Tool backup", &["json"])
                .pick_file();
            let Some(path) = path else { return; };
            if let Err(error) = backup_io::load_backup(&path) {
                self.status = format!("Could not load settings backup: {error}");
                return;
            }
            let reload_result: AppResult<()> = (|| {
                self.settings = Settings::load()?;
                self.keybinds = Keybinds::load()?;
                self._sib = Sib::load()?;
                Ok(())
            })();
            match reload_result {
                Ok(()) => {
                    self.refresh_menu();
                    self.restart_hotkeys();
                    self.status = "Settings backup loaded".to_string();
                }
                Err(error) => self.status = format!("Backup loaded, but app state could not refresh: {error}"),
            }
        }
    }

    fn handle_popup_result(&mut self, result: PopupResult) {
        match result {
            PopupResult::SaveInput(setting, value) => {
                let value = sanitize_input(&value, 10_000);
                self.settings.insert(setting, serde_json::Value::String(value));
                self.save_settings();
                self.refresh_menu();
            }
            PopupResult::SaveKeybind(id, binding) => {
                self.keybinds.insert(id, Some(binding));
                match self.keybinds.save() {
                    Ok(()) => {
                        self.status = "Keybind saved".to_string();
                        self.refresh_menu();
                        self.restart_hotkeys();
                    }
                    Err(error) => self.status = format!("Could not save keybind: {error}"),
                }
            }
            PopupResult::SaveNewKeybind { name, command } => {
                let name = sanitize_input(&name, 100);
                let command = sanitize_input(&command, 1000);
                if name.trim().is_empty() || command.trim().is_empty() {
                    self.status = "Enter both a name and a command".to_string();
                    return;
                }
                let timestamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos();
                let id = format!("custom_{timestamp}");
                let custom = self.settings.inner.entry("custom_keybinds".to_string())
                    .or_insert_with(|| serde_json::Value::Array(Vec::new()));
                if !custom.is_array() { *custom = serde_json::Value::Array(Vec::new()); }
                custom.as_array_mut().unwrap().push(serde_json::json!({
                    "id": id.clone(),
                    "name": name,
                    "command": command,
                }));
                self.keybinds.insert(id, None);
                if let Err(error) = self.settings.save().and_then(|_| self.keybinds.save()) {
                    self.status = format!("Could not save custom keybind: {error}");
                    return;
                }
                self.refresh_menu();
                self.restart_hotkeys();
                self.status = "Custom keybind added; assign its shortcut from the Hotkeys menu".to_string();
            }
            PopupResult::SaveEditedKeybind { id, name, command } => {
                let name = sanitize_input(&name, 100);
                let command = sanitize_input(&command, 1000);
                if name.trim().is_empty() || command.trim().is_empty() {
                    self.status = "Enter both a name and a command".to_string();
                    return;
                }
                let custom = self.settings.get_mut("custom_keybinds").and_then(|value| value.as_array_mut())
                    .and_then(|items| items.iter_mut().find(|item| item.get("id").and_then(|value| value.as_str()) == Some(id.as_str())));
                let Some(custom) = custom else {
                    self.status = "Custom keybind was not found".to_string();
                    return;
                };
                custom["name"] = serde_json::Value::String(name);
                custom["command"] = serde_json::Value::String(command);
                match self.settings.save() {
                    Ok(()) => {
                        self.refresh_menu();
                        self.restart_hotkeys();
                        self.status = "Custom keybind updated".to_string();
                    }
                    Err(error) => self.status = format!("Could not save custom keybind: {error}"),
                }
            }
            PopupResult::DeleteKeybind { id, is_builtin } => {
                self.keybinds.remove(&id);
                if is_builtin {
                    self.settings.insert(format!("deleted_keybinds_{id}"), serde_json::Value::Bool(true));
                    let deleted = self.settings.inner.entry("deleted_keybinds".to_string())
                        .or_insert_with(|| serde_json::Value::Array(Vec::new()));
                    if !deleted.is_array() { *deleted = serde_json::Value::Array(Vec::new()); }
                    if !deleted.as_array().unwrap().iter().any(|item| item.as_str() == Some(&id)) {
                        deleted.as_array_mut().unwrap().push(serde_json::Value::String(id));
                    }
                } else if let Some(custom) = self.settings.get_mut("custom_keybinds").and_then(|value| value.as_array_mut()) {
                    custom.retain(|item| item.get("id").and_then(|value| value.as_str()) != Some(id.as_str()));
                }
                let _ = self.keybinds.save();
                self.save_settings();
                self.refresh_menu();
                self.restart_hotkeys();
            }
            PopupResult::SaveNewDepartmentRadio { name, command } => {
                let name = sanitize_input(&name, 100);
                let command = sanitize_input(&command, 1000);
                if name.trim().is_empty() || command.trim().is_empty() {
                    self.status = "Enter both a name and a radio call".to_string();
                    return;
                }
                let timestamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos();
                let id = format!("custom_{timestamp}");
                let custom = self.settings.inner.entry("custom_department_radio".to_string())
                    .or_insert_with(|| serde_json::Value::Array(Vec::new()));
                if !custom.is_array() { *custom = serde_json::Value::Array(Vec::new()); }
                custom.as_array_mut().unwrap().push(serde_json::json!({
                    "id": id,
                    "name": name,
                    "command": command,
                }));
                self.save_settings();
                self.refresh_menu();
                self.status = "Department radio item added".to_string();
            }
            PopupResult::SaveEditedDepartmentRadio { id, name, command } => {
                let name = sanitize_input(&name, 100);
                let command = sanitize_input(&command, 1000);
                if name.trim().is_empty() || command.trim().is_empty() {
                    self.status = "Enter both a name and a radio call".to_string();
                    return;
                }
                let custom = self.settings.inner.entry("custom_department_radio".to_string())
                    .or_insert_with(|| serde_json::Value::Array(Vec::new()));
                if !custom.is_array() { *custom = serde_json::Value::Array(Vec::new()); }
                let items = custom.as_array_mut().unwrap();
                if let Some(entry) = items.iter_mut().find(|item| item.get("id").and_then(|value| value.as_str()) == Some(id.as_str())) {
                    entry["name"] = serde_json::Value::String(name);
                    entry["command"] = serde_json::Value::String(command);
                } else {
                    items.push(serde_json::json!({
                        "id": id,
                        "name": name,
                        "command": command,
                    }));
                }
                self.save_settings();
                self.refresh_menu();
                self.status = "Department radio item updated".to_string();
            }
            PopupResult::DeleteDepartmentRadio { id, is_builtin } => {
                if is_builtin {
                    let deleted = self.settings.inner.entry("deleted_department_radio".to_string())
                        .or_insert_with(|| serde_json::Value::Array(Vec::new()));
                    if !deleted.is_array() { *deleted = serde_json::Value::Array(Vec::new()); }
                    if !deleted.as_array().unwrap().iter().any(|item| item.as_str() == Some(id.as_str())) {
                        deleted.as_array_mut().unwrap().push(serde_json::Value::String(id.clone()));
                    }
                }
                if let Some(custom) = self.settings.get_mut("custom_department_radio").and_then(|value| value.as_array_mut()) {
                    custom.retain(|item| item.get("id").and_then(|value| value.as_str()) != Some(id.as_str()));
                }
                self.save_settings();
                self.refresh_menu();
                self.status = "Department radio item deleted".to_string();
            }
        }
    }

    fn draw_popup(&mut self, ctx: &egui::Context) {
        let Some(popup) = self.popup.as_mut() else { return; };
        let mut open = true;
        let mut result = None;
        let title = match popup {
            Popup::Input { title, .. } => title.clone(),
            Popup::Keybind { id, .. } => format!("Assign keybind · {id}"),
            Popup::AddKeybind { .. } => "Add Custom Keybind".to_string(),
            Popup::EditKeybind { .. } => "Edit Custom Keybind".to_string(),
            Popup::DeleteKeybind { id, .. } => format!("Delete keybind · {id}"),
            Popup::AddDepartmentRadio { .. } => "Add Department Radio Item".to_string(),
            Popup::EditDepartmentRadio { .. } => "Edit Department Radio Item".to_string(),
            Popup::DeleteDepartmentRadio { .. } => "Delete Department Radio Item".to_string(),
            Popup::About => "About SD Tool".to_string(),
        };
        egui::Window::new(title)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .frame(Frame::new().fill(PANEL).stroke(Stroke::new(1.0, GOLD_DARK)).corner_radius(CornerRadius::same(12)).inner_margin(Margin::same(18)))
            .show(ctx, |ui| match popup {
                Popup::Input { setting, value, .. } => {
                    ui.label("New value");
                    ui.add_space(4.0);
                    let response = ui.add(
                        egui::TextEdit::singleline(value)
                            .desired_width(340.0)
                            .margin(Margin::symmetric(12, 9)),
                    );
                    response.request_focus();
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() { result = Some(None); }
                        if ui.add_enabled(!value.trim().is_empty(), egui::Button::new("Save").fill(GOLD).stroke(Stroke::NONE)).clicked() {
                            result = Some(Some(PopupResult::SaveInput(setting.clone(), value.clone())));
                        }
                    });
                }
                Popup::Keybind { id, modifier, key } => {
                    ui.label("Choose a modifier and key. The shortcut takes effect as soon as you save it.");
                    ui.add_space(12.0);
                    let modifier_label = if modifier.is_empty() { "No modifier".to_string() } else { modifier.clone() };
                    let key_label = if key.is_empty() { "Select key".to_string() } else { key.clone() };
                    egui::ComboBox::from_id_salt("keybind_modifier")
                        .selected_text(modifier_label)
                        .show_ui(ui, |ui| {
                            for option in hotkeys::modifier_options() {
                                let label = if option.is_empty() { "No modifier" } else { option };
                                ui.selectable_value(modifier, option.to_string(), label);
                            }
                        });
                    egui::ComboBox::from_id_salt("keybind_key")
                        .selected_text(key_label)
                        .show_ui(ui, |ui| {
                            for option in hotkeys::key_options() {
                                ui.selectable_value(key, option.clone(), option);
                            }
                        });
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() { result = Some(None); }
                        if ui.add_enabled(!key.is_empty(), egui::Button::new("Save keybind").fill(GOLD).stroke(Stroke::NONE)).clicked() {
                            let binding = if modifier.is_empty() { key.clone() } else { format!("{modifier}+{key}") };
                            if hotkeys::validate_keybind(&binding) {
                                result = Some(Some(PopupResult::SaveKeybind(id.clone(), binding)));
                            }
                        }
                    });
                }
                Popup::AddKeybind { name, command } => {
                    ui.label("Choose a name and the command this shortcut should send.");
                    ui.add_space(8.0);
                    ui.label("Name");
                    ui.add(egui::TextEdit::singleline(name).desired_width(340.0).margin(Margin::symmetric(12, 9)));
                    ui.add_space(6.0);
                    ui.label("Command");
                    ui.add(egui::TextEdit::singleline(command).desired_width(340.0).margin(Margin::symmetric(12, 9)));
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() { result = Some(None); }
                        if ui.add_enabled(!name.trim().is_empty() && !command.trim().is_empty(), egui::Button::new("Add keybind").fill(GOLD).stroke(Stroke::NONE)).clicked() {
                            result = Some(Some(PopupResult::SaveNewKeybind { name: name.clone(), command: command.clone() }));
                        }
                    });
                }
                Popup::EditKeybind { id, name, command } => {
                    ui.label("Update the shortcut name and command.");
                    ui.add_space(8.0);
                    ui.label("Name");
                    ui.add(egui::TextEdit::singleline(name).desired_width(340.0).margin(Margin::symmetric(12, 9)));
                    ui.add_space(6.0);
                    ui.label("Command");
                    ui.add(egui::TextEdit::singleline(command).desired_width(340.0).margin(Margin::symmetric(12, 9)));
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() { result = Some(None); }
                        if ui.add_enabled(!name.trim().is_empty() && !command.trim().is_empty(), egui::Button::new("Save changes").fill(GOLD).stroke(Stroke::NONE)).clicked() {
                            result = Some(Some(PopupResult::SaveEditedKeybind { id: id.clone(), name: name.clone(), command: command.clone() }));
                        }
                    });
                }
                Popup::DeleteKeybind { id, is_builtin } => {
                    ui.label(format!("Remove the assigned shortcut for {id}?"));
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() { result = Some(None); }
                        if ui.add(egui::Button::new("Delete").fill(Color32::from_rgb(151, 57, 53)).stroke(Stroke::NONE)).clicked() {
                            result = Some(Some(PopupResult::DeleteKeybind { id: id.clone(), is_builtin: *is_builtin }));
                        }
                    });
                }
                Popup::AddDepartmentRadio { name, command } => {
                    ui.label("Choose a name and the radio call this item sends.");
                    ui.add_space(8.0);
                    ui.label("Name");
                    ui.add(egui::TextEdit::singleline(name).desired_width(340.0).margin(Margin::symmetric(12, 9)));
                    ui.add_space(6.0);
                    ui.label("Radio call");
                    ui.add(egui::TextEdit::singleline(command).desired_width(340.0).margin(Margin::symmetric(12, 9)));
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() { result = Some(None); }
                        if ui.add_enabled(!name.trim().is_empty() && !command.trim().is_empty(), egui::Button::new("Add item").fill(GOLD).stroke(Stroke::NONE)).clicked() {
                            result = Some(Some(PopupResult::SaveNewDepartmentRadio { name: name.clone(), command: command.clone() }));
                        }
                    });
                }
                Popup::EditDepartmentRadio { id, name, command } => {
                    ui.label("Update the item name and the radio call it sends.");
                    ui.add_space(8.0);
                    ui.label("Name");
                    ui.add(egui::TextEdit::singleline(name).desired_width(340.0).margin(Margin::symmetric(12, 9)));
                    ui.add_space(6.0);
                    ui.label("Radio call");
                    ui.add(egui::TextEdit::singleline(command).desired_width(340.0).margin(Margin::symmetric(12, 9)));
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() { result = Some(None); }
                        if ui.add_enabled(!name.trim().is_empty() && !command.trim().is_empty(), egui::Button::new("Save changes").fill(GOLD).stroke(Stroke::NONE)).clicked() {
                            result = Some(Some(PopupResult::SaveEditedDepartmentRadio { id: id.clone(), name: name.clone(), command: command.clone() }));
                        }
                    });
                }
                Popup::DeleteDepartmentRadio { id, is_builtin } => {
                    ui.label("Remove this item from the Department Radio menu?");
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() { result = Some(None); }
                        if ui.add(egui::Button::new("Delete").fill(Color32::from_rgb(151, 57, 53)).stroke(Stroke::NONE)).clicked() {
                            result = Some(Some(PopupResult::DeleteDepartmentRadio { id: id.clone(), is_builtin: *is_builtin }));
                        }
                    });
                }
                Popup::About => {
                    ui.vertical_centered(|ui| {
                        ui.add(egui::Image::new((self.logo.id(), Vec2::splat(68.0))).corner_radius(CornerRadius::same(10)));
                        ui.add_space(10.0);
                        ui.label(RichText::new(format!("SD Tool {}", env!("CARGO_PKG_VERSION"))).size(18.0).strong().color(TEXT));
                        ui.label(RichText::new("Windows desktop helper for LSSD roleplay").size(11.0).color(MUTED));
                    });
                    ui.add_space(14.0);
                    ui.label(RichText::new("Original developer").strong().color(GOLD));
                    ui.label("Xylum - original SD Tool and Electron application");
                    ui.add_space(8.0);
                    ui.label(RichText::new("Rust version maintainer").strong().color(GOLD));
                    ui.label("@fulcain - maintains and updates this Rust version");
                    ui.add_space(12.0);
                    ui.label(RichText::new("Licensed under MIT").size(10.0).color(MUTED));
                    ui.add_space(12.0);
                    if ui.add(egui::Button::new("Close").fill(GOLD).stroke(Stroke::NONE)).clicked() {
                        result = Some(None);
                    }
                }
            });
        if !open { self.popup = None; }
        if let Some(result) = result {
            self.popup = None;
            if let Some(result) = result { self.handle_popup_result(result); }
        }
    }

    fn handle_events(&mut self, ctx: &egui::Context) {
        let hotkey_events: Vec<_> = self.hotkey_rx.try_iter().collect();
        for event in hotkey_events {
            match event {
                HotkeyEvent::Navigate(key) => self.navigate(&key),
                HotkeyEvent::Command(command) => self.run_command(command),
                HotkeyEvent::Focus => {
                    let level = if self.settings.get_bool_or("always_on_top", true) {
                        egui::WindowLevel::AlwaysOnTop
                    } else {
                        egui::WindowLevel::Normal
                    };
                    ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    self.focus_selected_item = self.popup.is_none();
                }
            }
        }
        let statuses: Vec<_> = self.status_rx.try_iter().collect();
        for status in statuses {
            match status {
                CommandStatus::InProgress => { self.in_progress = true; self.status = "Running command…".to_string(); }
                CommandStatus::Completed => { self.in_progress = false; self.status = "Completed".to_string(); }
                CommandStatus::Failed(message) => { self.in_progress = false; self.status = format!("Failed: {message}"); }
            }
        }
    }

    fn navigate(&mut self, direction: &str) {
        if self.in_progress || self.popup.is_some() { return; }
        let count = self.current_menu().len();
        if count == 0 { return; }
        match direction {
            "Up" => self.current_index = if self.current_index == 0 { count - 1 } else { self.current_index - 1 },
            "Down" => self.current_index = (self.current_index + 1) % count,
            "Back" => { self.go_back(); return; }
            "Enter" => { self.activate_current(); return; }
            _ => {}
        }
        self.scroll_to_selected = true;
    }
}

impl App for SdToolApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.icon_applied {
            focus::apply_taskbar_icon();
            self.icon_applied = true;
        }
        self.handle_events(&ctx);
        if self.available_update.is_none() {
            if let Ok(Some(version)) = self.update_rx.try_recv() {
                self.available_update = Some(version);
            }
        }
        let always_on_top = self.settings.get_bool_or("always_on_top", true);
        if always_on_top != self.applied_always_on_top {
            let level = if always_on_top {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            self.applied_always_on_top = always_on_top;
        }
        let keyboard = ctx.input(|input| {
            if input.modifiers != egui::Modifiers::NONE { return None; }
            if input.key_pressed(Key::ArrowUp) { Some("Up") }
            else if input.key_pressed(Key::ArrowDown) { Some("Down") }
            else if input.key_pressed(Key::Enter) { Some("Enter") }
            else if input.key_pressed(Key::Escape) || input.key_pressed(Key::Backspace) { Some("Back") }
            else { None }
        });
        if let Some(key) = keyboard { self.navigate(key); }

        let outer = ctx.input(|input| input.viewport().outer_rect);
        if let Some(rect) = outer {
            self.window_state.x = rect.left() as i32;
            self.window_state.y = rect.top() as i32;
            self.window_state.width = rect.width() as i32;
            self.window_state.height = rect.height() as i32;
        }

        let mut activated = None;
        egui::CentralPanel::default().frame(Frame::new().fill(BG).inner_margin(Margin::same(16))).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::new((self.logo.id(), Vec2::splat(52.0)))
                        .corner_radius(CornerRadius::same(8)),
                );
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("SD TOOL").size(22.0).strong().color(TEXT));
                    let path = if self.menu_path.is_empty() { "LSSD · QUICK MENU".to_string() } else { self.menu_path.join("  /  ") };
                    ui.label(RichText::new(path).size(11.0).strong().color(GOLD));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !self.menu_stack.is_empty() && ui.add(egui::Button::new("<  BACK").fill(ROW).stroke(Stroke::new(1.0, GOLD_DARK))).clicked() {
                        self.go_back();
                    }
                });
            });

            if let Some(version) = self.available_update.clone() {
                if !self.update_notice_dismissed {
                    ui.add_space(10.0);
                    Frame::new()
                        .fill(GOLD_DARK)
                        .stroke(Stroke::new(1.0, GOLD))
                        .corner_radius(CornerRadius::same(9))
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("UPDATE AVAILABLE · v{version}"))
                                    .strong().color(GOLD_LIGHT));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.small_button("Dismiss").clicked() {
                                        self.update_notice_dismissed = true;
                                    }
                                    ui.hyperlink_to("View release", update_check::RELEASE_URL);
                                });
                            });
                        });
                }
            }

            ui.add_space(16.0);

            let items = self.current_menu();
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                for (index, item) in items.iter().enumerate() {
                    let selected = index == self.current_index;
                    let fill = if selected { GOLD_DARK } else { ROW };
                    let stroke = if selected { Stroke::new(1.5, GOLD) } else { Stroke::new(1.0, Color32::from_rgb(43, 48, 57)) };
                    let icon = menu_item_icon(item);
                    let card = Frame::new().fill(fill).stroke(stroke).corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(12, 8));
                    let response = card.show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_min_height(42.0);
                        ui.horizontal(|ui| {
                            let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), egui::Sense::hover());
                            icon.paint(ui.painter(), icon_rect.shrink(5.0), if selected { GOLD_LIGHT } else { MUTED });
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&item.name).size(14.0).strong().color(TEXT));
                                let detail = item.description.as_deref().unwrap_or_else(|| match &item.kind {
                                    MenuItemKind::Submenu(_) => "OPEN SECTION",
                                    MenuItemKind::Action(_) => "RUN ACTION",
                                    MenuItemKind::Setting { .. } => "EDIT SETTING",
                                    MenuItemKind::Toggle { .. } => "TOGGLE OPTION",
                                    MenuItemKind::Colours { .. } | MenuItemKind::Locations { .. } => "CHOOSE VALUE",
                                });
                                ui.label(RichText::new(detail).size(9.0).strong().color(if selected { GOLD_LIGHT } else { MUTED }));
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(if matches!(&item.kind, MenuItemKind::Submenu(_)) { "›" } else { "" }).size(22.0).color(GOLD_LIGHT));
                            });
                        });
                    }).response.interact(egui::Sense::click());
                    if selected && self.focus_selected_item {
                        response.request_focus();
                        self.focus_selected_item = false;
                    }
                    if selected && self.scroll_to_selected {
                        response.scroll_to_me(Some(Align::Center));
                        self.scroll_to_selected = false;
                    }
                    if response.hovered() { self.current_index = index; }
                    if response.clicked() { self.current_index = index; activated = Some(index); }
                    ui.add_space(6.0);
                }
            });

            ui.add_space(4.0);
            Frame::new().fill(PANEL).corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&self.status).size(11.0).color(TEXT));
                });
                ui.label(RichText::new("↑ ↓ Move    ENTER Select    ESC Back").size(9.0).color(MUTED));
            });

            if let Some(rect) = outer {
                if ctx.input(|input| input.viewport().close_requested()) {
                    let _ = self.window_state.save();
                }
                let _ = rect;
            }
        });
        if let Some(index) = activated { self.current_index = index; self.activate_current(); }
        self.draw_popup(&ctx);
        ctx.request_repaint_after(Duration::from_millis(35));
    }
}

impl Drop for SdToolApp {
    fn drop(&mut self) { let _ = self.window_state.save(); }
}

pub fn configure_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = PANEL;
    visuals.extreme_bg_color = Color32::from_rgb(15, 17, 21);
    visuals.faint_bg_color = PANEL;
    visuals.selection.bg_fill = GOLD;
    visuals.selection.stroke = Stroke::new(1.0, GOLD_LIGHT);
    visuals.widgets.noninteractive.bg_fill = PANEL;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.inactive.bg_fill = ROW;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.hovered.bg_fill = ROW_HOVER;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, GOLD_LIGHT);
    visuals.widgets.active.bg_fill = GOLD_DARK;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, GOLD_LIGHT);
    visuals.window_stroke = Stroke::new(1.0, GOLD_DARK);
    ctx.set_visuals(visuals);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 5.0);
    ctx.set_style_of(egui::Theme::Dark, style);
}

fn sanitize_input(s: &str, max_len: usize) -> String {
    let value: String = s.chars().filter(|ch| matches!(ch, '\n' | '\t' | '\r') || !ch.is_control()).collect();
    let value = value.trim();
    if value.len() > max_len { value[..max_len].to_string() } else { value.to_string() }
}
