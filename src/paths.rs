use std::path::{Path, PathBuf};

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
}

/// Expande `~` y `~/...` al home del usuario.
pub fn expand_tilde(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home) = home_dir() {
            return home.join(rest);
        }
    }
    if path == "~" {
        if let Some(home) = home_dir() {
            return home;
        }
    }
    PathBuf::from(path)
}

/// Muestra una ruta usando `~` para el home (para que sea corta y legible).
pub fn display_path(path: &Path) -> String {
    if let Some(home) = home_dir() {
        if let Ok(rel) = path.strip_prefix(&home) {
            return format!("~/{}", rel.display());
        }
    }
    path.display().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_tilde_path() {
        let home = home_dir().expect("no HOME");
        assert_eq!(expand_tilde("~/Projects"), home.join("Projects"));
    }

    #[test]
    fn expands_bare_tilde() {
        let home = home_dir().expect("no HOME");
        assert_eq!(expand_tilde("~"), home);
    }

    #[test]
    fn passes_through_absolute_path() {
        assert_eq!(expand_tilde("/tmp/foo"), PathBuf::from("/tmp/foo"));
    }

    #[test]
    fn displays_home_as_tilde() {
        let home = home_dir().expect("no HOME");
        assert_eq!(display_path(&home.join("Projects")), "~/Projects");
    }

    #[test]
    fn displays_non_home_as_is() {
        assert_eq!(display_path(Path::new("/tmp/foo")), "/tmp/foo");
    }
}
