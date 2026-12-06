# Changelog

Todos los cambios relevantes de este proyecto se documentan en este archivo.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y
el proyecto usa [Versionado Semántico](https://semver.org/lang/es/).

## [Unreleased]

### Añadido

- Fechas mostradas en la hora local del sistema.
- Copia y movimiento en segundo plano con barra de progreso, archivo actual y
  botón/tecla para cancelar.
- Persistencia del idioma, carpeta, orden, filtros de ocultos, panel derecho y
  tamaño/posición de la ventana entre ejecuciones.
- Límites de seguridad al extraer ZIP (100.000 entradas y 8 GiB) para evitar
  bombas de descompresión.
- Los errores al abrir archivos o entradas ZIP ahora se muestran en la interfaz.
- Copia y movimiento de archivos con nombres no UTF-8 conservando el nombre.

### Documentación

- README con badges, descarga, verificación SHA-256 y aviso de SmartScreen.
- Guías `SECURITY.md` y `CONTRIBUTING.md`, código de conducta, plantillas de
  issues/PR y configuración de Dependabot.
- Checksum `SHA256SUMS.txt` adjunto en las releases de Windows.

## [0.1.0] - 2026-12-05

### Añadido

- Exploración de directorios con análisis del tamaño real de carpetas y desglose
  por extensión.
- Búsqueda por nombre, extensión y tamaño, en la carpeta actual, subcarpetas o
  todo el disco.
- Vistas previas de texto, imágenes, binarios (cabecera hexadecimal) y contenido
  de archivos ZIP.
- Operaciones de archivos: nueva carpeta, renombrar, copiar/cortar/pegar,
  copiar ruta y envío a la papelera con confirmación.
- Comprimir selección en ZIP, extraer todo o una entrada concreta, filtrar dentro
  del ZIP y abrir entradas con el sistema.
- Orden por nombre, tamaño, tipo y fecha de modificación, ascendente y
  descendente.
- Visibilidad de archivos ocultos (atributos de Windows, dotfiles y flag de
  macOS).
- Navegación por teclado y atajos para las operaciones habituales.
- Interfaz bilingüe español/inglés.
- Soporte multiplataforma (Windows, Linux y macOS).
- CI con formato, clippy, pruebas y release automático de Windows.

[Unreleased]: https://github.com/Alamguti/explorador_archivos/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Alamguti/explorador_archivos/releases/tag/v0.1.0
