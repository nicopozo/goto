# goto

"Go To Project" — un launcher de proyectos rápido y simple, hecho en Rust con egui.

![goto](assets/screenshot.png)

## Qué hace

Muestra las carpetas dentro de tu carpeta de proyectos (por defecto `~/Projects`),
con los proyectos recientes primero. Te deja filtrar escribiendo (con fuzzy search) y
abrir el proyecto seleccionado con la app que elijas.

- **Vive en la bandeja del sistema (tray):** con ícono propio (template en macOS, se adapta a barra clara/oscura).
- **Instancia única:** si volvés a ejecutar `goto`, muestra la ventana existente en vez de abrir otra (Unix domain socket en macOS/Linux y puerto local en Windows).
- **Sin ventanas duplicadas (macOS):** si el proyecto ya está abierto en la app elegida, enfoca esa ventana en lugar de abrir otra nueva (requiere permiso de Accesibilidad). En Linux y Windows abre la app directamente.
- **Acceso rápido a la config:** botón de engranaje abajo a la derecha para abrir `config.toml` con el editor por defecto.

## Uso

```sh
cargo run
```

Para instalar el binario release en `~/.cargo/bin/goto`:

```sh
cargo install --path .
```

### Atajos

- Escribí para filtrar proyectos (fuzzy: `cw` matchea `cayetano-web`).
- `Up` / `Down` mover la selección.
- `Tab` cambiar la app.
- `Enter` abrir (o enfocar si ya está abierto en macOS).
- `Esc` limpiar la búsqueda (o esconder la ventana si está vacía).
- Hotkey global `Cmd+Shift+K` para mostrar/esconder desde cualquier app (si la ventana quedó atrás sin foco, la trae al frente al primer toque).
- `Cmd+Q` (macOS) / `Ctrl+Q` / **Salir** en el tray para cerrar. Cerrar la ventana (`X`) solo la esconde.

## Configuración

En el primer arranque se crea `~/.config/goto/config.toml` (Linux/macOS) o
`%APPDATA%/goto/config.toml` (Windows). Podés abrirlo directo desde el botón de
engranaje en la esquina inferior derecha. Ahí cambiás la carpeta, el hotkey y las apps.
Hay un [`config.example.toml`](config.example.toml) en el repo con todos los campos
comentados.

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

## Notas de macOS

- Para que `goto` pueda detectar y enfocar ventanas ya abiertas, habilitalo en
  **Ajustes del Sistema → Privacidad y seguridad → Accesibilidad**.
- Si recompilás un binario sin firma de Apple, macOS puede invalidar el permiso
  anterior (en ese caso `goto` avisa `sin permiso Accesibilidad` en la barra de estado).
