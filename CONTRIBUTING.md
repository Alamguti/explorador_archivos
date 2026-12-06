# Contribuir

¡Gracias por querer mejorar el proyecto! Esta guía resume cómo preparar el
entorno, ejecutar las comprobaciones y enviar cambios.

## Requisitos

- [Rust](https://rustup.rs/) estable (ver `rust-toolchain.toml`).
- **Windows**: Visual Studio Build Tools con *Desarrollo de escritorio con C++*.
- **Linux**: dependencias de egui:

  ```bash
  sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxi-dev libxrandr-dev libgl1-mesa-dev
  ```

- **macOS**: Xcode Command Line Tools.

## Puesta en marcha

```bash
git clone https://github.com/Alamguti/explorador_archivos.git
cd explorador_archivos
cargo run
```

## Comprobaciones obligatorias

Antes de abrir un Pull Request, ejecuta:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

El CI ejecuta exactamente estas comprobaciones en Windows y Linux.

## Estilo de código

- Formato con `rustfmt` (por defecto).
- Sin advertencias de `clippy`.
- Mantén la internacionalización ES/EN: cualquier texto visible debe añadirse en
  `src/i18n.rs`.
- Las operaciones de archivos y ZIP nuevas deben ir en `src/fs/ops.rs` y cubrirse
  con pruebas.

## Pull Requests

1. Crea una rama descriptiva: `feat/..., fix/..., docs/...`.
2. Añade o actualiza pruebas para los cambios de comportamiento.
3. Actualiza `CHANGELOG.md` si el cambio es visible para el usuario.
4. Rellena la plantilla del Pull Request y enlaza el issue relacionado.

## Reportar errores

Usa las plantillas de issues. Para problemas de seguridad, sigue
[`SECURITY.md`](SECURITY.md) y **no** abras un issue público.
