use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::paths::home_dir;

#[derive(Debug, Serialize, Deserialize)]
pub struct App {
    pub name: String,
    /// Comando para abrir el proyecto. `{}` se reemplaza por la ruta.
    /// El literal `"terminal"` abre una terminal en la carpeta del proyecto.
    pub command: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub projects_dir: String,
    pub hotkey: String,
    #[serde(default = "default_window_size")]
    pub window_size: [f32; 2],
    /// Nombres de proyectos abiertos, del más reciente al más viejo.
    #[serde(default)]
    pub recent: Vec<String>,
    pub apps: Vec<App>,
}

fn default_window_size() -> [f32; 2] {
    [620.0, 460.0]
}

impl Default for Config {
    fn default() -> Self {
        Self {
            projects_dir: "~/Projects".to_string(),
            hotkey: "cmd+shift+k".to_string(),
            window_size: [620.0, 460.0],
            recent: Vec::new(),
            apps: vec![
                App {
                    name: "Zed".into(),
                    command: "zed {}".into(),
                },
                App {
                    name: "VS Code".into(),
                    command: "code {}".into(),
                },
                App {
                    name: "IntelliJ".into(),
                    command: "idea {}".into(),
                },
                App {
                    name: "Antigravity".into(),
                    command: "agy-ide {}".into(),
                },
                App {
                    name: "Terminal".into(),
                    command: "terminal".into(),
                },
            ],
        }
    }
}

pub fn config_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().unwrap_or_else(|| PathBuf::from(".")));

    #[cfg(not(target_os = "windows"))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| home_dir().map(|h| h.join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));

    base.join("goto").join("config.toml")
}

pub fn save_config(config: &Config) {
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = toml::to_string_pretty(config) {
        let _ = std::fs::write(&path, text);
    }
}

pub fn load_config() -> Config {
    let path = config_path();
    if let Ok(contents) = std::fs::read_to_string(&path) {
        if let Ok(config) = toml::from_str::<Config>(&contents) {
            return config;
        }
    }

    // Escribe la config por defecto para que sepas dónde editarla.
    let config = Config::default();
    save_config(&config);
    config
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_has_five_apps() {
        let config = Config::default();
        assert_eq!(config.apps.len(), 5);
        assert_eq!(config.apps[0].name, "Zed");
        assert_eq!(config.apps[4].name, "Terminal");
    }

    #[test]
    fn config_round_trips_through_toml() {
        let config = Config::default();
        let text = toml::to_string_pretty(&config).unwrap();
        let parsed: Config = toml::from_str(&text).unwrap();
        assert_eq!(parsed.apps.len(), config.apps.len());
        assert_eq!(parsed.hotkey, config.hotkey);
        assert_eq!(parsed.projects_dir, config.projects_dir);
        assert_eq!(parsed.window_size, config.window_size);
    }

    #[test]
    fn missing_optional_fields_get_defaults() {
        // Una config vieja (sin window_size ni recent) debe seguir parseando.
        let text = r#"
projects_dir = "~/Code"
hotkey = "cmd+shift+j"

[[apps]]
name = "Zed"
command = "zed {}"
"#;
        let config: Config = toml::from_str(text).unwrap();
        assert_eq!(config.window_size, [620.0, 460.0]);
        assert!(config.recent.is_empty());
        assert_eq!(config.apps.len(), 1);
    }
}
