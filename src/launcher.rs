use eframe::egui;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::path::PathBuf;
use std::time::Duration;

use crate::config::{config_path, save_config, Config};
use crate::fuzzy::fuzzy_match_positions;
use crate::hotkey::register_hotkey;
use crate::instance::InstanceGuard;
use crate::launch::{launch, open_file, LaunchResult};
use crate::paths::{display_path, expand_tilde};
use crate::projects::{scan_projects, sort_by_recent, Project};
use crate::tray::{build_tray, Tray, TrayAction};
use crate::ui::{app_pill, config_button, folder_chooser, project_row, setup_style, ACCENT};

#[cfg(target_os = "macos")]
use crate::tray::hide_dock_icon;

pub struct Launcher {
    config: Config,
    root: PathBuf,
    projects: Vec<Project>,
    app_index: usize,
    query: String,
    selected: usize,
    status: Option<String>,
    focus_query: bool,
    hidden: bool,
    needs_scroll: bool,
    pick_folder: bool,
    quitting: bool,
    frames: u32,
    /// Se mantiene vivo para que el registro del hotkey siga activo.
    #[allow(dead_code)]
    hotkey_manager: Option<GlobalHotKeyManager>,
    hotkey_id: Option<u32>,
    tray: Option<Tray>,
    instance: InstanceGuard,
}

impl Launcher {
    pub fn new(cc: &eframe::CreationContext<'_>, config: Config, instance: InstanceGuard) -> Self {
        setup_style(&cc.egui_ctx);

        #[cfg(target_os = "macos")]
        hide_dock_icon();

        let root = expand_tilde(&config.projects_dir);
        let mut projects = scan_projects(&root);
        sort_by_recent(&mut projects, &config.recent);
        let (hotkey_manager, hotkey_id) = register_hotkey(&config.hotkey);
        let tray = build_tray();

        Self {
            config,
            root,
            projects,
            app_index: 0,
            query: String::new(),
            selected: 0,
            status: None,
            focus_query: true,
            hidden: true,
            needs_scroll: false,
            pick_folder: false,
            quitting: false,
            frames: 0,
            hotkey_manager,
            hotkey_id,
            tray,
            instance,
        }
    }

    /// Índices de los proyectos que matchean, junto con las posiciones del match.
    fn matched(&self) -> Vec<(usize, Vec<usize>)> {
        let q = self.query.trim().to_lowercase();
        if q.is_empty() {
            self.projects
                .iter()
                .enumerate()
                .map(|(i, _)| (i, Vec::new()))
                .collect()
        } else {
            self.projects
                .iter()
                .enumerate()
                .filter_map(|(i, p)| fuzzy_match_positions(&q, &p.name).map(|pos| (i, pos)))
                .collect()
        }
    }

    fn open_project(&mut self, ctx: &egui::Context, index: usize) {
        let (name, app_name, result) = {
            let project = &self.projects[index];
            let app = &self.config.apps[self.app_index];
            (project.name.clone(), app.name.clone(), launch(app, project))
        };
        match result {
            Ok(LaunchResult::Opened) => {
                self.record_recent(&name);
                self.status = Some(format!("{name} -> {app_name}"));
                self.hide(ctx);
            }
            Ok(LaunchResult::Focused) => {
                self.record_recent(&name);
                self.status = Some(format!("{name} (ya abierta en {app_name})"));
                self.hide(ctx);
            }
            Ok(LaunchResult::OpenedNoFocusPermission) => {
                self.record_recent(&name);
                self.status = Some(format!("{name} -> {app_name} (sin permiso Accesibilidad)"));
                self.hide(ctx);
            }
            Err(e) => {
                self.status = Some(format!("No se pudo abrir {name}: {e}"));
            }
        }
    }

    fn record_recent(&mut self, name: &str) {
        self.config.recent.retain(|r| r != name);
        self.config.recent.insert(0, name.to_string());
        self.config.recent.truncate(50);
        sort_by_recent(&mut self.projects, &self.config.recent);
        save_config(&self.config);
    }

    fn show(&mut self, ctx: &egui::Context) {
        self.hidden = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        self.query.clear();
        self.focus_query = true;
    }

    fn hide(&mut self, ctx: &egui::Context) {
        self.hidden = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
    }

    fn toggle_visible(&mut self, ctx: &egui::Context) {
        let focused = ctx.input(|i| i.focused);
        if self.hidden || !focused {
            self.show(ctx);
        } else {
            self.hide(ctx);
        }
    }

    fn choose_folder(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_directory(&self.root)
            .pick_folder()
        {
            self.config.projects_dir = display_path(&path);
            self.root = path;
            self.projects = scan_projects(&self.root);
            sort_by_recent(&mut self.projects, &self.config.recent);
            self.selected = 0;
            self.query.clear();
            save_config(&self.config);
        }
    }
}

impl eframe::App for Launcher {
    /// Corre aunque la ventana esté oculta; acá poll-eamos el hotkey global.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(id) = self.hotkey_id {
            while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
                if event.id() == id && event.state() == HotKeyState::Pressed {
                    self.toggle_visible(ctx);
                }
            }
            ctx.request_repaint_after(Duration::from_millis(100));
        }

        // Otra instancia pidió mostrar la ventana existente.
        if self.instance.poll_show() {
            self.show(ctx);
        }

        // Menú de la bandeja de sistema.
        let action = self.tray.as_ref().and_then(|t| t.poll());
        match action {
            Some(TrayAction::ToggleVisible) => self.toggle_visible(ctx),
            Some(TrayAction::Quit) => {
                self.quitting = true;
                save_config(&self.config);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            None => {}
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // Mantener el tamaño actual para persistirlo al salir/ocultar.
        let size = ui.max_rect().size();
        if size.x > 100.0 && size.y > 100.0 {
            self.config.window_size = [size.x, size.y];
        }

        // eframe muestra la ventana al final del primer frame (para evitar el
        // flash blanco), así que la ocultamos de nuevo en los frames siguientes.
        self.frames += 1;
        if self.frames > 1 && self.frames < 5 && self.hidden {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        // --- Cerrar (X) → ocultar; Cmd+Q / Ctrl+Q / Tray Salir → salir ---
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            self.hidden = true;
            save_config(&self.config);
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        let quit = ctx.input(|i| {
            (i.modifiers.command && i.key_pressed(egui::Key::Q))
                || (i.modifiers.ctrl && i.key_pressed(egui::Key::Q))
        });
        if quit {
            self.quitting = true;
            save_config(&self.config);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        // --- Teclado ---
        let matched = self.matched();
        let count = matched.len();

        if !matched.is_empty() {
            self.selected = self.selected.min(count - 1);
        }

        if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) && count > 0 {
            self.selected = (self.selected + 1).min(count - 1);
            self.needs_scroll = true;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) && count > 0 {
            self.selected = self.selected.saturating_sub(1);
            self.needs_scroll = true;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Tab)) && !self.config.apps.is_empty() {
            let shift = ctx.input(|i| i.modifiers.shift);
            let n = self.config.apps.len();
            self.app_index = if shift {
                (self.app_index + n - 1) % n
            } else {
                (self.app_index + 1) % n
            };
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            if let Some(&(idx, _)) = matched.get(self.selected) {
                self.open_project(&ctx, idx);
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.query.is_empty() {
                self.toggle_visible(&ctx);
            } else {
                self.query.clear();
            }
        }

        // --- UI ---
        egui::Panel::top("search").show(ui, |ui| {
            ui.add_space(8.0);

            let search = ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Buscar proyecto…")
                    .font(egui::TextStyle::Heading)
                    .desired_width(f32::INFINITY),
            );
            if self.focus_query {
                search.request_focus();
                self.focus_query = false;
            }

            ui.add_space(8.0);
            ui.separator();
        });

        egui::Panel::bottom("footer").show(ui, |ui| {
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);

            ui.horizontal_wrapped(|ui| {
                ui.label("Abrir con:");
                for (i, app) in self.config.apps.iter().enumerate() {
                    if app_pill(ui, i == self.app_index, &app.name).clicked() {
                        self.app_index = i;
                    }
                }
            });

            ui.add_space(6.0);

            ui.horizontal(|ui| {
                if let Some(status) = &self.status {
                    ui.label(egui::RichText::new(status.clone()).small().color(ACCENT));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if config_button(ui)
                        .on_hover_text("Abrir config.toml")
                        .clicked()
                    {
                        self.status = match open_file(&config_path()) {
                            Ok(()) => Some("Config abierta".into()),
                            Err(e) => Some(format!("No se pudo abrir la config: {e}")),
                        };
                    }
                    ui.add_space(6.0);
                    if folder_chooser(ui, &display_path(&self.root))
                        .on_hover_text("Cambiar carpeta de proyectos")
                        .clicked()
                    {
                        self.pick_folder = true;
                    }
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new("Up/Down mover · Tab app · Enter abrir · Esc cerrar")
                            .small()
                            .weak(),
                    );
                });
            });

            ui.add_space(8.0);
        });

        egui::CentralPanel::default().show(ui, |ui| {
            if self.projects.is_empty() {
                ui.add_space(8.0);
                ui.label(format!(
                    "No se encontraron carpetas en {}",
                    display_path(&self.root)
                ));
            } else if count == 0 {
                ui.add_space(8.0);
                ui.label(format!("Sin resultados para \"{}\"", self.query.trim()));
            } else {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for (i, &(idx, ref positions)) in matched.iter().enumerate() {
                            let project = &self.projects[idx];
                            let selected = i == self.selected;
                            let resp = project_row(ui, &project.name, positions, selected);
                            if selected && self.needs_scroll {
                                resp.scroll_to_me(Some(egui::Align::Center));
                                self.needs_scroll = false;
                            }
                            if resp.clicked() {
                                self.selected = i;
                            }
                            if resp.double_clicked() {
                                self.selected = i;
                                self.open_project(&ctx, idx);
                            }
                        }
                    });
            }
        });

        // Abrir el selector de carpeta si se pidió.
        if self.pick_folder {
            self.pick_folder = false;
            self.choose_folder();
        }
    }
}
