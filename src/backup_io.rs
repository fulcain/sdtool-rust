use crate::error::{AppError, AppResult};
use crate::settings;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::Path;

const BACKUP_FILES: [(&str, fn() -> AppResult<std::path::PathBuf>); 3] = [
    (settings::SETTINGS_FILE, settings::settings_path),
    (settings::KEYBINDS_FILE, settings::keybinds_path),
    (settings::SIB_FILE, settings::sib_path),
];

pub fn save_backup(path: &Path) -> AppResult<()> {
    let mut bundle = Map::new();
    for (name, get_path) in BACKUP_FILES {
        let source = get_path()?;
        let data = std::fs::read_to_string(source)?;
        let json: Value = serde_json::from_str(&data)?;
        bundle.insert(name.to_string(), json);
    }
    std::fs::write(path, serde_json::to_vec_pretty(&Value::Object(bundle))?)?;
    Ok(())
}

pub fn load_backup(path: &Path) -> AppResult<()> {
    let data = std::fs::read(path)?;
    let bundle: Value = serde_json::from_slice(&data)?;
    let bundle = bundle
        .as_object()
        .ok_or_else(|| AppError::other("The selected backup must contain a JSON object."))?;

    let settings_data = bundle.get(settings::SETTINGS_FILE);
    let keybinds_data = bundle.get(settings::KEYBINDS_FILE);
    let sib_data = bundle.get(settings::SIB_FILE);
    if settings_data.is_none() && keybinds_data.is_none() && sib_data.is_none() {
        return Err(AppError::other("This file does not contain SD Tool settings, keybinds, or DD data."));
    }

    let settings_inner: Option<BTreeMap<String, Value>> = settings_data
        .map(|value| serde_json::from_value(value.clone()))
        .transpose()?;
    let keybinds_inner: Option<BTreeMap<String, Option<String>>> = keybinds_data
        .map(|value| serde_json::from_value(value.clone()))
        .transpose()?;
    if let Some(sib) = sib_data {
        if !sib.is_object() || !sib.get("traces").is_some_and(Value::is_array) {
            return Err(AppError::other("The backup's sib.json data is not valid."));
        }
    }

    if let Some(inner) = settings_inner {
        std::fs::write(settings::settings_path()?, serde_json::to_vec_pretty(&inner)?)?;
    }
    if let Some(inner) = keybinds_inner {
        std::fs::write(settings::keybinds_path()?, serde_json::to_vec_pretty(&inner)?)?;
    }
    if let Some(sib) = sib_data {
        std::fs::write(settings::sib_path()?, serde_json::to_vec_pretty(sib)?)?;
    }
    Ok(())
}
