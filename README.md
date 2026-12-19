# goto

"Go To Project" — un launcher de proyectos rápido y simple, hecho en Rust con egui.

![goto](assets/screenshot.png)

## Qué hace

Muestra las carpetas dentro de tu carpeta de proyectos (por defecto `~/Projects`),
te deja filtrar escribiendo (con fuzzy search) y abrir el proyecto seleccionado con
la app que elijas.

## Uso

```sh
cargo run
```

### Atajos

- Escribí para filtrar proyectos (fuzzy: `cw` matchea `cayetano-web`).
- `↑` / `↓` mover la selección.
- `Tab` cambiar la app.
- `Enter` abrir.
- `Esc` limpiar la búsqueda (o esconder la ventana si está vacía).
- Hotkey global `Cmd+Shift+K` para mostrar/esconder desde cualquier app.
- `Cmd+Q` (macOS) / `Ctrl+Q` para salir. Cerrar la ventana (X) solo la esconde.

## Configuración

En el primer arranque se crea `~/.config/goto/config.toml` (Linux/macOS) o
`%APPDATA%/goto/config.toml` (Windows). Ahí podés cambiar la carpeta, el hotkey y
las apps. Hay un [`config.example.toml`](config.example.toml) en el repo con todos
los campos comentados.

```toml
projects_dir = "~/Projects"
hotkey = "cmd+shift+k"

[[apps]]
name = "Zed"
command = "zed {}"

[[apps]]
name = "IntelliJ"
command = "idea {}"

[[apps]]
name = "Terminal"
command = "terminal"
```

El `{}` en `command` se reemplaza por la ruta del proyecto. `terminal` es un caso
especial que abre una terminal en la carpeta del proyecto.
