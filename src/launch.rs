use std::path::Path;
use std::process::Command;

use crate::config::App;
use crate::focus::{focus_existing_window, FocusOutcome};
use crate::projects::Project;

/// Resultado de abrir un proyecto: si se lanzó una ventana nueva o se enfocó una existente.
pub enum LaunchResult {
    Opened,
    Focused,
    /// Se abrió una ventana nueva porque macOS no permitió leer las ventanas abiertas.
    OpenedNoFocusPermission,
}

/// Lanza la app configurada sobre el proyecto, o enfoca su ventana si ya está abierta.
pub fn launch(app: &App, project: &Project) -> std::io::Result<LaunchResult> {
    let focus_outcome = focus_existing_window(&app.name, &app.command, &project.name);
    if matches!(focus_outcome, FocusOutcome::Focused) {
        return Ok(LaunchResult::Focused);
    }

    if app.command.trim() == "terminal" {
        open_terminal(&project.path)?;
    } else {
        let mut parts = app.command.split_whitespace();
        let program = parts
            .next()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "comando vacío"))?;

        let path_str = project.path.to_string_lossy();
        let mut cmd = Command::new(program);
        for arg in parts {
            cmd.arg(expand_arg(arg, &path_str));
        }
        cmd.current_dir(&project.path);
        spawn_gui(cmd)?;
    }

    if matches!(focus_outcome, FocusOutcome::PermissionDenied) {
        return Ok(LaunchResult::OpenedNoFocusPermission);
    }

    Ok(LaunchResult::Opened)
}

/// Reemplaza `{}` por la ruta del proyecto dentro de un argumento.
fn expand_arg(arg: &str, path: &str) -> String {
    if arg.contains("{}") {
        arg.replace("{}", path)
    } else {
        arg.to_string()
    }
}

fn spawn_gui(mut cmd: Command) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn()?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn open_terminal(path: &Path) -> std::io::Result<()> {
    Command::new("open")
        .args(["-a", "Terminal"])
        .arg(path)
        .spawn()?;
    Ok(())
}

#[cfg(target_os = "windows")]
fn open_terminal(path: &Path) -> std::io::Result<()> {
    if Command::new("wt").arg("-d").arg(path).spawn().is_err() {
        Command::new("cmd").args(["/c", "start"]).arg(path).spawn()?;
    }
    Ok(())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn open_terminal(path: &Path) -> std::io::Result<()> {
    let term = std::env::var("TERMINAL").unwrap_or_else(|_| "x-terminal-emulator".into());
    Command::new(term).current_dir(path).spawn()?;
    Ok(())
}

/// Abre un archivo (por ejemplo `config.toml`) con el editor por defecto del sistema.
#[cfg(target_os = "macos")]
pub fn open_file(path: &Path) -> std::io::Result<()> {
    Command::new("open").arg("-t").arg(path).spawn()?;
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn open_file(path: &Path) -> std::io::Result<()> {
    let mut cmd = Command::new("cmd");
    cmd.args(["/c", "start", ""]).arg(path);
    spawn_gui(cmd)?;
    Ok(())
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn open_file(path: &Path) -> std::io::Result<()> {
    Command::new("xdg-open").arg(path).spawn()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::expand_arg;

    #[test]
    fn replaces_placeholder() {
        assert_eq!(expand_arg("{}", "/x/y"), "/x/y".to_string());
        assert_eq!(expand_arg("--dir={}", "/x/y"), "--dir=/x/y".to_string());
    }

    #[test]
    fn keeps_args_without_placeholder() {
        assert_eq!(expand_arg("zed", "/x/y"), "zed".to_string());
        assert_eq!(expand_arg(".", "/x/y"), ".".to_string());
    }
}
