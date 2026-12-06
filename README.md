# Explorador de Archivos y Tamaños

Aplicación de escritorio para explorar el sistema de archivos, analizar tamaños de carpetas por extensión, previsualizar contenido y gestionar archivos (copiar, mover, renombrar, comprimir y extraer ZIP). Escrita en **Rust** con **egui/eframe**, con interfaz bilingüe **ES/EN**.

![Rust](https://img.shields.io/badge/Rust-2021-orange)
![egui](https://img.shields.io/badge/egui-0.29-blue)
![Platform](https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-multiplataforma-lightgrey)

## Características

- 📊 **Análisis de tamaños**: calcula el peso real de cada carpeta y su desglose por extensión.
- 🗂 **Navegación**: historial atrás/adelante, subir nivel, barra de ruta editable y accesos rápidos (Escritorio, Documentos, Descargas, OneDrive).
- 🔎 **Búsqueda**: por nombre, por extensión (`ext:mp4` o `.mp4`) y por tamaño (`>500mb`), en la carpeta actual, subcarpetas o todo el disco.
- 👁 **Vistas previas**: texto, imágenes, binarios (cabecera hexadecimal) y contenido de archivos ZIP.
- 🧰 **Operaciones**: nueva carpeta, renombrar, copiar/cortar/pegar, copiar ruta y envío a la papelera con confirmación.
- 🗜 **ZIP**: comprimir selección, extraer todo o una entrada concreta, filtrar dentro del ZIP y abrir entradas con el sistema.
- 🕒 **Orden y columnas**: nombre, tamaño, tipo y fecha de modificación, con orden ascendente/descendente.
- 👻 **Archivos ocultos**: visibles u ocultos según preferencia (atributos de Windows, dotfiles y flag de macOS).
- ⌨️ **Teclado**: navegación y atajos para todas las operaciones habituales.
- 🌐 **Multiplataforma**: Windows, Linux y macOS.

## Requisitos

- [Rust](https://rustup.rs/) estable (edición 2021).
- **Windows**: Visual Studio Build Tools con la carga de trabajo *Desarrollo de escritorio con C++* (toolchain MSVC).
- **Linux**: dependencias del sistema para egui:

  ```bash
  sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libgl1-mesa-dev
  ```

- **macOS**: Xcode Command Line Tools.

## Compilar y ejecutar

```bash
# Desarrollo
cargo run

# Optimizado
cargo build --release
```

El binario queda en:

- Windows: `target\release\explorador_archivos.exe`
- Linux/macOS: `target/release/explorador_archivos`

## Pruebas y calidad

```bash
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

## Release

El workflow [`.github/workflows/ci.yml`](.github/workflows/ci.yml) compila y publica un `.zip` para Windows al subir un tag que empiece por `v`:

```bash
git tag v0.1.0
git push origin v0.1.0
```

El artefacto se adjunta automáticamente a la sección **Releases** del repositorio.

## Atajos de teclado

| Atajo | Acción |
| --- | --- |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Copiar / cortar / pegar |
| `Ctrl+A` | Seleccionar todo |
| `Ctrl+F` | Ir a la búsqueda |
| `Ctrl+H` | Mostrar/ocultar archivos ocultos |
| `Ctrl+Shift+N` | Nueva carpeta |
| `F2` | Renombrar |
| `Supr` | Enviar a la papelera (pide confirmación) |
| `Enter` | Abrir |
| `Flechas ↑/↓` | Mover selección |
| `Backspace` | Subir un nivel |
| `Alt+←` / `Alt+→` | Atrás / adelante |
| `Esc` | Cancelar / limpiar |

## Estructura del proyecto

```
src/
├── main.rs              # Punto de entrada eframe/egui
├── action.rs            # Acciones de UI desacopladas del estado
├── state.rs             # Estado de la aplicación y procesamiento de acciones
├── i18n.rs              # Textos ES/EN
├── fs/
│   ├── mod.rs           # Tipos comunes, tamaños, fechas, ocultos
│   ├── scanner.rs       # Listado de directorios y cálculo de árboles
│   ├── search.rs        # Búsqueda recursiva
│   ├── preview_loader.rs# Vistas previas y lectura de ZIP
│   └── ops.rs           # Operaciones de archivos y ZIP
└── ui/
    ├── mod.rs           # App, atajos de teclado y modales
    ├── top_bar.rs       # Barra superior
    ├── sidebar.rs       # Accesos rápidos y discos
    ├── file_list.rs     # Lista virtualizada de archivos
    └── right_panel.rs   # Vista previa y resumen de extensiones
```

## Licencia

Distribuido bajo la licencia MIT. Consulta [`LICENSE`](LICENSE).
