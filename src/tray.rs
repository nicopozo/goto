use tray_icon::{
    menu::{Menu, MenuEvent, MenuId, MenuItem},
    Icon, TrayIcon, TrayIconBuilder,
};

pub enum TrayAction {
    ToggleVisible,
    Quit,
}

/// Ícono + menú de la bandeja de sistema.
pub struct Tray {
    /// Se mantiene vivo para que el ícono siga en la bandeja.
    _tray: TrayIcon,
    show_id: MenuId,
    quit_id: MenuId,
}

pub fn build_tray() -> Option<Tray> {
    let menu = Menu::new();
    let show_item = MenuItem::new("Mostrar/Ocultar", true, None);
    let quit_item = MenuItem::new("Salir", true, None);
    menu.append(&show_item).ok()?;
    menu.append(&quit_item).ok()?;

    let show_id = show_item.id().clone();
    let quit_id = quit_item.id().clone();

    // macOS: ícono template (solo usa el canal alpha, se adapta a barra clara/oscura).
    #[cfg(target_os = "macos")]
    let tray = {
        let icon = make_icon([0, 0, 0])?;
        TrayIconBuilder::new()
            .with_icon_templated(icon)
            .with_menu(Box::new(menu))
            .with_tooltip("goto")
            .build()
            .ok()?
    };

    // Windows/Linux: el mismo ícono en blanco.
    #[cfg(not(target_os = "macos"))]
    let tray = {
        let icon = make_icon([255, 255, 255])?;
        TrayIconBuilder::new()
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .with_tooltip("goto")
            .build()
            .ok()?
    };

    Some(Tray {
        _tray: tray,
        show_id,
        quit_id,
    })
}

impl Tray {
    /// Devuelve la próxima acción pedida desde el menú (si hay).
    pub fn poll(&self) -> Option<TrayAction> {
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            if event.id == self.show_id {
                return Some(TrayAction::ToggleVisible);
            }
            if event.id == self.quit_id {
                return Some(TrayAction::Quit);
            }
        }
        None
    }
}

/// Dibuja una carpeta con una flecha "go to" (↗) calada adentro, con anti-aliasing por SDF.
fn make_icon(rgb: [u8; 3]) -> Option<Icon> {
    let size = 44u32;
    let s = size as f32;
    let aa = 0.75 / s;

    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let px = (x as f32 + 0.5) / s;
            let py = (y as f32 + 0.5) / s;
            let d = icon_sdf(px, py);
            let alpha = ((aa - d) / (2.0 * aa)).clamp(0.0, 1.0);
            rgba.extend_from_slice(&[rgb[0], rgb[1], rgb[2], (alpha * 255.0) as u8]);
        }
    }
    Icon::from_rgba(rgba, size, size).ok()
}

fn icon_sdf(px: f32, py: f32) -> f32 {
    // La solapa baja hasta el cuerpo para mantener continuo el borde izquierdo.
    let tab = rrect_sdf(px, py, 0.11, 0.20, 0.44, 0.50, 0.06);
    let body = rrect_sdf(px, py, 0.11, 0.31, 0.89, 0.81, 0.09);
    // Suavizado solo en el hombro interior para no abombar la pared izquierda.
    let folder = if px > 0.32 {
        smin(tab, body, 0.055)
    } else {
        tab.min(body)
    };

    // Flecha diagonal "↗" centrada ópticamente dentro del cuerpo de la carpeta.
    let stem = seg_sdf(px, py, 0.37, 0.67, 0.62, 0.43);
    let head_top = seg_sdf(px, py, 0.45, 0.43, 0.62, 0.43);
    let head_right = seg_sdf(px, py, 0.62, 0.43, 0.62, 0.59);
    let arrow = stem.min(head_top).min(head_right) - 0.046;

    folder.max(-arrow)
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

fn seg_sdf(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let denom = bax * bax + bay * bay;
    let h = if denom == 0.0 {
        0.0
    } else {
        ((pax * bax + pay * bay) / denom).clamp(0.0, 1.0)
    };
    (pax - bax * h).hypot(pay - bay * h)
}

fn rrect_sdf(px: f32, py: f32, left: f32, top: f32, right: f32, bottom: f32, r: f32) -> f32 {
    let cx = (left + right) * 0.5;
    let cy = (top + bottom) * 0.5;
    let hw = (right - left) * 0.5;
    let hh = (bottom - top) * 0.5;
    let r = r.min(hw).min(hh);
    let dx = (px - cx).abs() - (hw - r);
    let dy = (py - cy).abs() - (hh - r);
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r
}

/// Oculta el ícono del Dock (solo macOS): la app pasa a ser un "agente".
#[cfg(target_os = "macos")]
pub fn hide_dock_icon() {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};

    if let Some(mtm) = MainThreadMarker::new() {
        let app = NSApplication::sharedApplication(mtm);
        let _ = app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    }
}
