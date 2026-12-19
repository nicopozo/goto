use std::path::{Path, PathBuf};

pub struct Project {
    pub name: String,
    pub path: PathBuf,
}

/// Escanea las subcarpetas de `root` (ignorando las ocultas).
pub fn scan_projects(root: &Path) -> Vec<Project> {
    let mut projects = Vec::new();
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let path = entry.path();
            if path.is_dir() {
                projects.push(Project { name, path });
            }
        }
    }
    projects
}

/// Ordena: primero los usados recientemente (según `recent`), después alfabético.
pub fn sort_by_recent(projects: &mut [Project], recent: &[String]) {
    projects.sort_by(|a, b| {
        let ra = recent.iter().position(|r| r == &a.name);
        let rb = recent.iter().position(|r| r == &b.name);
        match (ra, rb) {
            (Some(x), Some(y)) => x.cmp(&y),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(name: &str) -> Project {
        Project {
            name: name.to_string(),
            path: PathBuf::from(name),
        }
    }

    fn names(projects: &[Project]) -> Vec<&str> {
        projects.iter().map(|p| p.name.as_str()).collect()
    }

    #[test]
    fn recent_first_then_alphabetical() {
        let mut projects = vec![
            project("zeta"),
            project("alpha"),
            project("beta"),
            project("gamma"),
        ];
        let recent = vec!["beta".to_string(), "alpha".to_string()];
        sort_by_recent(&mut projects, &recent);
        assert_eq!(names(&projects), vec!["beta", "alpha", "gamma", "zeta"]);
    }

    #[test]
    fn alphabetical_when_no_recent() {
        let mut projects = vec![project("beta"), project("alpha")];
        sort_by_recent(&mut projects, &[]);
        assert_eq!(names(&projects), vec!["alpha", "beta"]);
    }

    #[test]
    fn recent_unknown_names_fall_to_alphabetical() {
        let mut projects = vec![project("b"), project("a")];
        let recent = vec!["nope".to_string()];
        sort_by_recent(&mut projects, &recent);
        assert_eq!(names(&projects), vec!["a", "b"]);
    }
}
