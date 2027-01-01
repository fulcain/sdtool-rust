use crate::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

pub const APP_NAME: &str = "sdtool";
pub const SETTINGS_FILE: &str = "settings.json";
pub const KEYBINDS_FILE: &str = "keybinds.json";
pub const SIB_FILE: &str = "sib.json";
pub const WINDOW_STATE_FILE: &str = "window-position.json";

pub const DEFAULTS: &[(&str, &str)] = &[
    ("badge", "0"),
    ("radio", "916"),
    ("active_callsign", ""),
    ("pronoun", "they"),
    ("traffic_stop_citation", "VC02 - Speeding 2nd Degree"),
    ("traffic_stop_id", ""),
    ("traffic_stop_demerits", "2"),
    ("department_num_1015", "1"),
    ("department_eta_1015", "3"),
    ("trace", ""),
    ("custom_unit_1_callsign", ""),
    ("joining_callsign", ""),
    ("traffic_stop_colour", ""),
    ("traffic_stop_occupants", "2"),
    ("traffic_stop_location", ""),
    ("impound_plate", ""),
    ("impound_vehicle_colour", ""),
    ("impound_location", ""),
    ("impound_deputies", ""),
    ("impound_image_url", ""),
    ("impound_vehicle_condition", "Good"),
    ("impound_reason", ""),
    ("name", ""),
    ("department", "SD"),
    ("atc_departure_location", "Paleto"),
    ("atc_departure_entity", "Helipad 2"),
    ("atc_altitude", "2000"),
    ("atc_heading", "southbound"),
    ("atc_arrival_entity", "Helipad 1"),
    ("atc_arrival_location", "City Hall"),
    ("traffic_stop_vehicle", "Issi Sport"),
    ("traffic_stop_plate", ""),
    ("traffic_stop_ro", ""),
    ("impound_owner", ""),
    ("impound_vehicle_model", "Elegy Retro Custom"),
    ("impound_vehicle_plate", ""),
    ("impound_vehicle_owner", ""),
    ("callsign_1", ""),
    ("callsign_2", ""),
    ("callsign_4", ""),
    ("traffic_stop_apply_demerit", "false"),
    ("traffic_stop_reason", ""),
    ("callsign_3", ""),
    ("always_on_top", "true"),
    ("show_breadcrumb", "true"),
    ("command_delay_ms", "1500"),
    ("sib", ""),
];

pub fn app_data_dir() -> AppResult<PathBuf> {
    // The original Electron app hard-coded this profile location. Prefer it
    // whenever it already exists so installing the Rust app keeps using the
    // same settings, keybinds, and DD data as the old app.
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let legacy_dir = PathBuf::from(profile).join("AppData").join("Roaming").join(APP_NAME);
        if legacy_dir.exists() {
            return Ok(legacy_dir);
        }
    }
    let appdata = std::env::var("APPDATA").map_err(|_| {
        AppError::other("APPDATA environment variable not found")
    })?;
    Ok(PathBuf::from(appdata).join(APP_NAME))
}

pub fn ensure_app_dir() -> AppResult<PathBuf> {
    let dir = app_data_dir()?;
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn settings_path() -> AppResult<PathBuf> {
    Ok(ensure_app_dir()?.join(SETTINGS_FILE))
}

pub fn keybinds_path() -> AppResult<PathBuf> {
    Ok(ensure_app_dir()?.join(KEYBINDS_FILE))
}

pub fn sib_path() -> AppResult<PathBuf> {
    Ok(ensure_app_dir()?.join(SIB_FILE))
}

pub fn window_state_path() -> AppResult<PathBuf> {
    Ok(ensure_app_dir()?.join(WINDOW_STATE_FILE))
}

pub fn init_defaults() -> AppResult<()> {
    let path = settings_path()?;
    if !path.exists() {
        let mut map: BTreeMap<String, serde_json::Value> = BTreeMap::new();
        for (k, v) in DEFAULTS {
            map.insert(k.to_string(), serde_json::Value::String(v.to_string()));
        }
        map.insert("custom_keybinds".to_string(), serde_json::Value::Array(vec![]));
        map.insert("deleted_keybinds".to_string(), serde_json::Value::Array(vec![]));
        map.insert("menu_visibility".to_string(), serde_json::Value::Object(serde_json::Map::new()));
        map.insert("custom_department_radio".to_string(), serde_json::Value::Array(vec![]));
        map.insert("deleted_department_radio".to_string(), serde_json::Value::Array(vec![]));
        let json = serde_json::to_string_pretty(&map)?;
        std::fs::write(&path, json)?;
    }

    let path = keybinds_path()?;
    if !path.exists() {
        let default_keybinds = serde_json::json!({
            "up": "Ctrl+Shift+Up",
            "down": "Ctrl+Shift+Down",
            "back": "Ctrl+Shift+Left",
            "enter": "Ctrl+Shift+Right",
            "focus_app": "Ctrl+Shift+Space",
            "cruise_80": "Ctrl+NumDiv",
            "cruise_145": "Alt+NumDiv",
            "cruise_120": "Shift+NumDiv",
            "gate": "Ctrl+NumSub",
            "setcall": "Alt+NumSub",
            "delcruiser": "Shift+NumSub",
            "paytoll": "Ctrl+NumAdd",
            "take_stinger": "Ctrl+NumMult",
            "copy_lp": "Ctrl+Num1"
        });
        std::fs::write(&path, serde_json::to_string_pretty(&default_keybinds)?)?;
    }

    let path = sib_path()?;
    if !path.exists() {
        std::fs::write(&path, r#"{"traces":[]}"#)?;
    }

    let path = window_state_path()?;
    if !path.exists() {
        std::fs::write(
            &path,
            r#"{"x":100,"y":100,"width":400,"height":900}"#,
        )?;
    }

    Ok(())
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Settings {
    pub inner: BTreeMap<String, serde_json::Value>,
}

impl Settings {
    pub fn load() -> AppResult<Self> {
        let path = settings_path()?;
        let data = std::fs::read_to_string(&path).unwrap_or_else(|_| "{}".to_string());
        let inner: BTreeMap<String, serde_json::Value> = serde_json::from_str(&data).unwrap_or_default();
        Ok(Self { inner })
    }

    pub fn save(&self) -> AppResult<()> {
        let path = settings_path()?;
        let json = serde_json::to_string_pretty(&self.inner)?;
        std::fs::write(&path, json)?;
        Ok(())
    }

    pub fn get(&self, key: &str) -> Option<&serde_json::Value> {
        self.inner.get(key)
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut serde_json::Value> {
        self.inner.get_mut(key)
    }

    pub fn get_str(&self, key: &str) -> String {
        match self.inner.get(key) {
            Some(serde_json::Value::String(value)) => value.clone(),
            Some(serde_json::Value::Number(value)) => value.to_string(),
            Some(serde_json::Value::Bool(value)) => value.to_string(),
            _ => String::new(),
        }
    }

    pub fn get_bool(&self, key: &str) -> bool {
        match self.inner.get(key) {
            Some(serde_json::Value::Bool(true)) => true,
            Some(serde_json::Value::Number(n)) => n.as_i64().unwrap_or(0) != 0,
            Some(serde_json::Value::String(s)) => s == "true" || s == "1",
            _ => false,
        }
    }

    pub fn get_bool_or(&self, key: &str, default: bool) -> bool {
        if self.contains(key) { self.get_bool(key) } else { default }
    }

    pub fn insert(&mut self, key: impl Into<String>, value: serde_json::Value) {
        self.inner.insert(key.into(), value);
    }

    pub fn contains(&self, key: &str) -> bool {
        self.inner.contains_key(key)
    }

    pub fn keybind_deleted(&self, id: &str) -> bool {
        self.get_bool(&format!("deleted_keybinds_{id}"))
            || self
                .get("deleted_keybinds")
                .and_then(|value| value.as_array())
                .is_some_and(|items| items.iter().any(|item| item.as_str() == Some(id)))
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Keybinds {
    pub inner: BTreeMap<String, Option<String>>,
}

impl Keybinds {
    pub fn load() -> AppResult<Self> {
        let path = keybinds_path()?;
        let data = std::fs::read_to_string(&path).unwrap_or_default();
        let raw: BTreeMap<String, Option<String>> = serde_json::from_str(&data).unwrap_or_default();
        Ok(Self { inner: raw })
    }

    pub fn save(&self) -> AppResult<()> {
        let path = keybinds_path()?;
        let json = serde_json::to_string_pretty(&self.inner)?;
        std::fs::write(&path, json)?;
        Ok(())
    }

    pub fn get(&self, key: &str) -> Option<&Option<String>> {
        self.inner.get(key)
    }

    pub fn insert(&mut self, key: impl Into<String>, value: Option<String>) {
        self.inner.insert(key.into(), value);
    }

    pub fn remove(&mut self, key: &str) {
        self.inner.remove(key);
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Sib {
    pub traces: Vec<SibTrace>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SibTrace {
    pub name: String,
    pub number: i64,
}

impl Default for SibTrace {
    fn default() -> Self {
        Self { name: String::new(), number: 0 }
    }
}

impl Sib {
    pub fn load() -> AppResult<Self> {
        let path = sib_path()?;
        let data = std::fs::read_to_string(&path).unwrap_or_default();
        let v: serde_json::Value = serde_json::from_str(&data).unwrap_or_default();
        let traces = v
            .get("traces")
            .and_then(|t| t.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|item| {
                        let name = item.get(0).and_then(|n| n.as_str()).unwrap_or("").to_string();
                        let number = item.get(1).and_then(|n| n.as_i64()).unwrap_or(0);
                        Some(SibTrace { name, number })
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(Self { traces })
    }

}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WindowState {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl WindowState {
    pub fn load() -> AppResult<Self> {
        let path = window_state_path()?;
        let data = std::fs::read_to_string(&path).unwrap_or_default();
        let v: serde_json::Value = serde_json::from_str(&data).unwrap_or_default();
        Ok(Self {
            x: v.get("x").and_then(|x| x.as_i64()).unwrap_or(100) as i32,
            y: v.get("y").and_then(|y| y.as_i64()).unwrap_or(100) as i32,
            width: v.get("width").and_then(|w| w.as_i64()).unwrap_or(400) as i32,
            height: v.get("height").and_then(|h| h.as_i64()).unwrap_or(900) as i32,
        })
    }

    pub fn save(&self) -> AppResult<()> {
        let path = window_state_path()?;
        let json = serde_json::to_string_pretty(&serde_json::json!({
            "x": self.x,
            "y": self.y,
            "width": self.width,
            "height": self.height,
        }))?;
        std::fs::write(&path, json)?;
        Ok(())
    }
}
