use crate::model::Document;
use std::{fs, path::PathBuf};

fn document_path() -> Result<PathBuf, String> {
    let base = dirs::data_local_dir()
        .or_else(dirs::home_dir)
        .ok_or_else(|| "アプリデータ保存先を取得できません".to_owned())?;
    let dir = base.join("e-notecanvas");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("document.json"))
}

pub fn load() -> Result<Document, String> {
    let path = document_path()?;
    if !path.exists() {
        return Ok(Document::default());
    }
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

pub fn save(document: &Document) -> Result<(), String> {
    let path = document_path()?;
    let temp = path.with_extension("json.tmp");
    let raw = serde_json::to_string_pretty(document).map_err(|e| e.to_string())?;
    fs::write(&temp, raw).map_err(|e| e.to_string())?;
    fs::rename(&temp, &path).map_err(|e| e.to_string())
}
