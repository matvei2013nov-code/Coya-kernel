//! Модуль манифеста start.po

mod parser;

pub use parser::{Manifest, ManifestParser, ManifestError};

/// Структура манифеста ОС
#[derive(Debug, Clone)]
pub struct OsManifest {
    pub name: String,
    pub version: String,
    pub author: String,
    pub entry_point: String,
    pub resources: ResourcesConfig,
    pub apps: AppsConfig,
}

#[derive(Debug, Clone)]
pub struct ResourcesConfig {
    pub images_dir: String,
    pub sounds_dir: String,
    pub fonts_dir: String,
}

#[derive(Debug, Clone)]
pub struct AppsConfig {
    pub default_dir: String,
    pub preinstalled: Vec<String>,
}

impl OsManifest {
    /// Загрузка манифеста из start.po
    pub fn load(content: &str) -> Result<Self, ManifestError> {
        let parser = ManifestParser::new(content);
        parser.parse()
    }
}