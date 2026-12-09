use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Language {
    #[default]
    Spanish,
    English,
}

impl Language {
    pub fn label(self) -> &'static str {
        match self {
            Language::Spanish => "ES",
            Language::English => "EN",
        }
    }
}

#[derive(Clone, Copy)]
pub struct I18n {
    pub lang: Language,
}

impl I18n {
    pub fn new(lang: Language) -> Self {
        Self { lang }
    }

    pub fn app_title(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Explorador de Archivos y Tamaños",
            Language::English => "File Explorer and Sizes",
        }
    }

    pub fn back(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Atrás",
            Language::English => "Back",
        }
    }
    pub fn forward(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Adelante",
            Language::English => "Forward",
        }
    }
    pub fn up(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Subir nivel",
            Language::English => "Up one level",
        }
    }
    pub fn refresh(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "🔄 Recalcular",
            Language::English => "🔄 Refresh",
        }
    }
    pub fn name(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "📝 Nombre",
            Language::English => "📝 Name",
        }
    }
    pub fn size(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "📦 Tamaño",
            Language::English => "📦 Size",
        }
    }
    pub fn type_label(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "🏷 Tipo",
            Language::English => "🏷 Type",
        }
    }
    pub fn right_panel(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "◧ Panel derecho",
            Language::English => "◧ Right panel",
        }
    }
    pub fn path(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Ruta:",
            Language::English => "Path:",
        }
    }
    pub fn this_folder(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "📍 Esta carpeta",
            Language::English => "📍 This folder",
        }
    }
    pub fn subfolders(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "📂 + Subcarpetas",
            Language::English => "📂 + Subfolders",
        }
    }
    pub fn whole_disk(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "💽 Todo el disco",
            Language::English => "💽 Whole disk",
        }
    }
    pub fn search_placeholder(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "nombre, ext:mp4, >500mb...",
            Language::English => "name, ext:mp4, >500mb...",
        }
    }
    pub fn search_subfolders(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Buscar en subcarpetas...",
            Language::English => "Search in subfolders...",
        }
    }
    pub fn search_disk(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Buscar en todo el disco...",
            Language::English => "Search whole disk...",
        }
    }
    pub fn found_count(&self, n: usize) -> String {
        match self.lang {
            Language::Spanish => format!("{} hallados...", n),
            Language::English => format!("{} found...", n),
        }
    }
    pub fn quick_access(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Accesos rápidos",
            Language::English => "Quick access",
        }
    }
    pub fn home(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "🏠 Usuario",
            Language::English => "🏠 Home",
        }
    }
    pub fn desktop(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "🖥 Escritorio",
            Language::English => "🖥 Desktop",
        }
    }
    pub fn documents(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "📄 Documentos",
            Language::English => "📄 Documents",
        }
    }
    pub fn downloads(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "⬇ Descargas",
            Language::English => "⬇ Downloads",
        }
    }
    pub fn disks(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Discos",
            Language::English => "Disks",
        }
    }
    pub fn local_disk(&self, mount: &str) -> String {
        match self.lang {
            Language::Spanish => format!("💽 Disco local ({})", mount),
            Language::English => format!("💽 Local disk ({})", mount),
        }
    }
    pub fn free_of(&self, free: &str, total: &str) -> String {
        match self.lang {
            Language::Spanish => format!("{} libre de {}", free, total),
            Language::English => format!("{} free of {}", free, total),
        }
    }
    pub fn search_hint(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Consejo: usa la barra superior para buscar por nombre, extensión (.mp4) o tamaño (>500mb).",
            Language::English => "Tip: use the top bar to search by name, extension (.mp4), or size (>500mb).",
        }
    }
    pub fn active_filters(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "⚠ Filtros activos:",
            Language::English => "⚠ Active filters:",
        }
    }
    pub fn extension_filter(&self, ext: &str) -> String {
        match self.lang {
            Language::Spanish => format!("[Extensión: .{}]", ext),
            Language::English => format!("[Extension: .{}]", ext),
        }
    }
    pub fn search_filter(&self, scope: &str, query: &str) -> String {
        match self.lang {
            Language::Spanish => format!("[Búsqueda ({}): \"{}\"]", scope, query),
            Language::English => format!("[Search ({}): \"{}\"]", scope, query),
        }
    }
    pub fn clear_all(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "✖ Limpiar todos",
            Language::English => "✖ Clear all",
        }
    }
    pub fn col_name(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Nombre",
            Language::English => "Name",
        }
    }
    pub fn col_size(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Tamaño",
            Language::English => "Size",
        }
    }
    pub fn col_type(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Tipo",
            Language::English => "Type",
        }
    }
    pub fn col_percent(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "% del total",
            Language::English => "% of total",
        }
    }
    pub fn open_location(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "📂 Abrir ubicación del archivo",
            Language::English => "📂 Open file location",
        }
    }
    pub fn delete_to_trash(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "🗑 Enviar a la papelera",
            Language::English => "🗑 Move to trash",
        }
    }
    pub fn delete_n_to_trash(&self, n: usize) -> String {
        match self.lang {
            Language::Spanish => format!("🗑 Enviar {} elementos a la papelera", n),
            Language::English => format!("🗑 Move {} items to trash", n),
        }
    }
    pub fn showing_items(&self, count: usize, size: &str, selected: usize) -> String {
        match self.lang {
            Language::Spanish => format!(
                "Mostrando {} elementos ({})  |  Seleccionados: {}",
                count, size, selected
            ),
            Language::English => format!(
                "Showing {} items ({})  |  Selected: {}",
                count, size, selected
            ),
        }
    }
    pub fn searching_disk(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Buscando en disco...",
            Language::English => "Searching disk...",
        }
    }
    pub fn analyzing_tree(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Analizando árbol...",
            Language::English => "Analyzing tree...",
        }
    }
    pub fn drive(&self, mount: &str) -> String {
        match self.lang {
            Language::Spanish => format!("Unidad {}:", mount),
            Language::English => format!("Drive {}:", mount),
        }
    }
    pub fn preview(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "👁 Vista previa",
            Language::English => "👁 Preview",
        }
    }
    pub fn extensions(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "📊 Extensiones",
            Language::English => "📊 Extensions",
        }
    }
    pub fn preview_hint(&self) -> &'static str {
        match self.lang {
            Language::Spanish => {
                "Haz clic sobre cualquier archivo o carpeta para previsualizar su contenido."
            }
            Language::English => "Click any file or folder to preview its contents.",
        }
    }
    pub fn loading_preview(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Cargando vista previa...",
            Language::English => "Loading preview...",
        }
    }
    pub fn first_64kb(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "(Mostrando primeros 64 KB)",
            Language::English => "(Showing first 64 KB)",
        }
    }
    pub fn total_size(&self, size: &str) -> String {
        match self.lang {
            Language::Spanish => format!("Peso total: {}", size),
            Language::English => format!("Total size: {}", size),
        }
    }
    pub fn distinct_types(&self, n: usize) -> String {
        match self.lang {
            Language::Spanish => format!("Tipos de archivo distintos: {}", n),
            Language::English => format!("Distinct file types: {}", n),
        }
    }
    pub fn binary_file(&self, size: &str) -> String {
        match self.lang {
            Language::Spanish => format!("Archivo binario ({})", size),
            Language::English => format!("Binary file ({})", size),
        }
    }
    pub fn hex_header(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Cabecera hexadecimal (256 B):",
            Language::English => "Hex header (256 B):",
        }
    }
    pub fn remove_filter(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "✖ Quitar filtro",
            Language::English => "✖ Remove filter",
        }
    }
    pub fn no_files_analyzed(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Sin archivos analizados aún.",
            Language::English => "No files analyzed yet.",
        }
    }
    pub fn no_extension(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "(sin extensión)",
            Language::English => "(no extension)",
        }
    }
    pub fn files_count(&self, count: usize, pct: f32) -> String {
        match self.lang {
            Language::Spanish => format!("{} arch. ({:.1}%)", count, pct),
            Language::English => format!("{} files ({:.1}%)", count, pct),
        }
    }
    pub fn path_not_found(&self, path: &str) -> String {
        match self.lang {
            Language::Spanish => format!("La ruta '{}' no existe o no es una carpeta.", path),
            Language::English => format!("Path '{}' does not exist or is not a folder.", path),
        }
    }
    pub fn folder_label(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Carpeta de archivos",
            Language::English => "File folder",
        }
    }
    pub fn file_label(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Archivo",
            Language::English => "File",
        }
    }
    pub fn application(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Aplicación",
            Language::English => "Application",
        }
    }
    pub fn compressed(&self, ext: &str) -> String {
        match self.lang {
            Language::Spanish => format!("Archivo comprimido ({})", ext),
            Language::English => format!("Compressed archive ({})", ext),
        }
    }
    pub fn video(&self, ext: &str) -> String {
        match self.lang {
            Language::Spanish => format!("Video ({})", ext),
            Language::English => format!("Video ({})", ext),
        }
    }
    pub fn audio(&self, ext: &str) -> String {
        match self.lang {
            Language::Spanish => format!("Audio ({})", ext),
            Language::English => format!("Audio ({})", ext),
        }
    }
    pub fn image(&self, ext: &str) -> String {
        match self.lang {
            Language::Spanish => format!("Imagen ({})", ext),
            Language::English => format!("Image ({})", ext),
        }
    }
    pub fn pdf(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Documento PDF",
            Language::English => "PDF document",
        }
    }
    pub fn word_doc(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Documento Word",
            Language::English => "Word document",
        }
    }
    pub fn spreadsheet(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Hoja de cálculo",
            Language::English => "Spreadsheet",
        }
    }
    pub fn text_doc(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Documento de texto",
            Language::English => "Text document",
        }
    }
    pub fn source_code(&self, ext: &str) -> String {
        match self.lang {
            Language::Spanish => format!("Código fuente ({})", ext),
            Language::English => format!("Source code ({})", ext),
        }
    }
    pub fn file_with_ext(&self, ext: &str) -> String {
        match self.lang {
            Language::Spanish => format!("Archivo {}", ext),
            Language::English => format!("{} file", ext),
        }
    }
    pub fn read_dir_error(&self, err: &str) -> String {
        match self.lang {
            Language::Spanish => format!("Error al leer carpeta: {}", err),
            Language::English => format!("Error reading folder: {}", err),
        }
    }
    pub fn delete_error(&self, err: &str) -> String {
        match self.lang {
            Language::Spanish => format!("No se pudo eliminar: {}", err),
            Language::English => format!("Could not delete: {}", err),
        }
    }
    pub fn image_decode_error(&self, err: &str) -> String {
        match self.lang {
            Language::Spanish => format!("No se pudo decodificar imagen: {}", err),
            Language::English => format!("Could not decode image: {}", err),
        }
    }
    pub fn archive_items(&self, count: usize) -> String {
        match self.lang {
            Language::Spanish => format!("Contenido del ZIP · {} elementos", count),
            Language::English => format!("ZIP contents · {} items", count),
        }
    }
    pub fn archive_truncated(&self, limit: usize) -> String {
        match self.lang {
            Language::Spanish => format!("(Mostrando solo los primeros {} elementos)", limit),
            Language::English => format!("(Showing only the first {} items)", limit),
        }
    }
    pub fn archive_empty(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Este ZIP no contiene archivos.",
            Language::English => "This ZIP contains no files.",
        }
    }
    pub fn archive_open_hint(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Haz clic en un archivo del ZIP para previsualizarlo.",
            Language::English => "Click a file inside the ZIP to preview it.",
        }
    }
    pub fn archive_back(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "← Volver al ZIP",
            Language::English => "← Back to ZIP",
        }
    }
    pub fn archive_read_error(&self, err: &str) -> String {
        match self.lang {
            Language::Spanish => format!("No se pudo leer el ZIP: {}", err),
            Language::English => format!("Could not read the ZIP: {}", err),
        }
    }
    pub fn archive_entry_error(&self, err: &str) -> String {
        match self.lang {
            Language::Spanish => format!("No se pudo leer el archivo del ZIP: {}", err),
            Language::English => format!("Could not read the file inside the ZIP: {}", err),
        }
    }
    pub fn archive_image_too_large(&self, size: &str) -> String {
        match self.lang {
            Language::Spanish => format!("Imagen demasiado grande para previsualizar ({}).", size),
            Language::English => format!("Image too large to preview ({}).", size),
        }
    }
    pub fn archive_entry_sizes(&self, uncompressed: &str, compressed: &str) -> String {
        match self.lang {
            Language::Spanish => format!(
                "Sin comprimir: {} · Comprimido: {}",
                uncompressed, compressed
            ),
            Language::English => format!(
                "Uncompressed: {} · Compressed: {}",
                uncompressed, compressed
            ),
        }
    }
    pub fn modified(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "🕒 Fecha",
            Language::English => "🕒 Date",
        }
    }
    pub fn col_modified(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Modificado",
            Language::English => "Modified",
        }
    }
    pub fn show_hidden(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "👁 Ocultos",
            Language::English => "👁 Hidden",
        }
    }
    pub fn new_folder(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "📁+ Nueva carpeta",
            Language::English => "📁+ New folder",
        }
    }
    pub fn new_folder_title(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Nueva carpeta",
            Language::English => "New folder",
        }
    }
    pub fn new_folder_default(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Nueva carpeta",
            Language::English => "New folder",
        }
    }
    pub fn rename(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "✏ Renombrar",
            Language::English => "✏ Rename",
        }
    }
    pub fn rename_title(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Renombrar elemento",
            Language::English => "Rename item",
        }
    }
    pub fn copy(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "📋 Copiar",
            Language::English => "📋 Copy",
        }
    }
    pub fn cut(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "✂ Cortar",
            Language::English => "✂ Cut",
        }
    }
    pub fn paste(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "📌 Pegar aquí",
            Language::English => "📌 Paste here",
        }
    }
    pub fn paste_n(&self, n: usize) -> String {
        match self.lang {
            Language::Spanish => format!("📌 Pegar {} elementos", n),
            Language::English => format!("📌 Paste {} items", n),
        }
    }
    pub fn copy_path(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "🔗 Copiar ruta",
            Language::English => "🔗 Copy path",
        }
    }
    pub fn compress_zip(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "🗜 Comprimir en ZIP",
            Language::English => "🗜 Compress to ZIP",
        }
    }
    pub fn extract_zip_here(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "📦 Extraer ZIP en carpeta",
            Language::English => "📦 Extract ZIP to folder",
        }
    }
    pub fn extract_all(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "📦 Extraer todo",
            Language::English => "📦 Extract all",
        }
    }
    pub fn extract_file(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "⬇ Extraer archivo",
            Language::English => "⬇ Extract file",
        }
    }
    pub fn open_external(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "🚀 Abrir con sistema",
            Language::English => "🚀 Open with system",
        }
    }
    pub fn archive_filter_hint(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Filtrar dentro del ZIP...",
            Language::English => "Filter inside ZIP...",
        }
    }
    pub fn confirm_delete_title(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Confirmar eliminación",
            Language::English => "Confirm deletion",
        }
    }
    pub fn confirm_delete_msg(&self, count: usize, first_name: Option<&str>) -> String {
        match self.lang {
            Language::Spanish => {
                if count == 1 {
                    format!(
                        "¿Enviar '{}' a la papelera de reciclaje?",
                        first_name.unwrap_or("")
                    )
                } else {
                    format!("¿Enviar {} elementos a la papelera de reciclaje?", count)
                }
            }
            Language::English => {
                if count == 1 {
                    format!("Move '{}' to the recycle bin?", first_name.unwrap_or(""))
                } else {
                    format!("Move {} items to the recycle bin?", count)
                }
            }
        }
    }
    pub fn confirm(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Confirmar",
            Language::English => "Confirm",
        }
    }
    pub fn create(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Crear",
            Language::English => "Create",
        }
    }
    pub fn cancel(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Cancelar",
            Language::English => "Cancel",
        }
    }
    pub fn invalid_name(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "El nombre no es válido o está vacío.",
            Language::English => "The name is empty or invalid.",
        }
    }
    pub fn op_error(&self, err: &str) -> String {
        match self.lang {
            Language::Spanish => format!("Error en operación: {}", err),
            Language::English => format!("Operation failed: {}", err),
        }
    }
    pub fn open_error(&self, err: &str) -> String {
        match self.lang {
            Language::Spanish => format!("No se pudo abrir el archivo: {}", err),
            Language::English => format!("Could not open the file: {}", err),
        }
    }
    pub fn extracted_to(&self, target: &str) -> String {
        match self.lang {
            Language::Spanish => format!("Extraído en: {}", target),
            Language::English => format!("Extracted to: {}", target),
        }
    }
    pub fn compressed_to(&self, target: &str) -> String {
        match self.lang {
            Language::Spanish => format!("Comprimido en: {}", target),
            Language::English => format!("Compressed to: {}", target),
        }
    }
    pub fn copying(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Copiando…",
            Language::English => "Copying…",
        }
    }
    pub fn moving(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Moviendo…",
            Language::English => "Moving…",
        }
    }
    pub fn copying_item(&self, index: usize, total: usize, name: &str) -> String {
        match self.lang {
            Language::Spanish => format!("{} de {}: {}", index, total, name),
            Language::English => format!("{} of {}: {}", index, total, name),
        }
    }
    pub fn operation_cancelled(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Operación cancelada.",
            Language::English => "Operation cancelled.",
        }
    }
    pub fn archive_too_large(&self, limit: &str, entries: usize) -> String {
        match self.lang {
            Language::Spanish => format!(
                "El archivo supera el límite de extracción (máx. {} o {} entradas).",
                limit, entries
            ),
            Language::English => format!(
                "The archive exceeds the extraction limit (max {} or {} entries).",
                limit, entries
            ),
        }
    }
    pub fn path_copied(&self) -> &'static str {
        match self.lang {
            Language::Spanish => "Ruta copiada al portapapeles.",
            Language::English => "Path copied to clipboard.",
        }
    }
}
