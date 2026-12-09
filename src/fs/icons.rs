use eframe::egui;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::thread;

#[derive(Clone, Debug)]
pub struct IconRequest {
    pub key: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub extension: String,
}

/// Clave de caché: por ruta para tipos con icono embebido, por extensión para el resto.
pub fn icon_key(item_path: &Path, is_dir: bool, extension: &str) -> String {
    if is_dir {
        return "__dir__".to_string();
    }
    let ext = extension.to_ascii_lowercase();
    match ext.as_str() {
        // Estos suelen llevar icono propio (instaladores, accesos directos, etc.)
        "exe" | "lnk" | "ico" | "scr" | "cur" | "ani" | "url" | "pif" | "msc" => {
            format!("path:{}", item_path.to_string_lossy().to_lowercase())
        }
        _ => format!("ext:{}", ext),
    }
}

pub fn spawn_icon_loader(
    requests: Vec<IconRequest>,
    tx: Sender<(String, Option<egui::ColorImage>)>,
) {
    if requests.is_empty() {
        return;
    }
    thread::spawn(move || {
        let mut seen: HashSet<String> = HashSet::new();
        for req in requests {
            if !seen.insert(req.key.clone()) {
                continue;
            }
            let img = load_icon(&req.path, req.is_dir, &req.extension);
            if tx.send((req.key, img)).is_err() {
                break;
            }
        }
    });
}

#[cfg(windows)]
fn load_icon(path: &Path, is_dir: bool, extension: &str) -> Option<egui::ColorImage> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Graphics::Gdi::{
        DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_DIRECTORY;
    use windows_sys::Win32::UI::Shell::{
        SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_SMALLICON, SHGFI_USEFILEATTRIBUTES,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

    unsafe {
        let mut flags = SHGFI_ICON | SHGFI_SMALLICON;
        let mut attrs: u32 = 0;

        // Para extensiones genéricas pedimos por "file.ext" con USEFILEATTRIBUTES (más rápido y no falla si la ruta es rara).
        // Para tipos con icono embebido usamos la ruta real.
        let use_path = matches!(
            extension.to_ascii_lowercase().as_str(),
            "exe" | "lnk" | "ico" | "scr" | "cur" | "ani" | "url" | "pif" | "msc"
        );

        let wide: Vec<u16> = if use_path {
            OsStr::new(path)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect()
        } else if is_dir {
            flags |= SHGFI_USEFILEATTRIBUTES;
            attrs = FILE_ATTRIBUTE_DIRECTORY;
            OsStr::new("folder")
                .encode_wide()
                .chain(std::iter::once(0))
                .collect()
        } else {
            flags |= SHGFI_USEFILEATTRIBUTES;
            let fake = if extension.is_empty() {
                "file".to_string()
            } else {
                format!("file.{}", extension)
            };
            OsStr::new(&fake)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect()
        };

        let mut shfi: SHFILEINFOW = std::mem::zeroed();
        let res = SHGetFileInfoW(
            wide.as_ptr(),
            attrs,
            &mut shfi,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            flags,
        );
        if res == 0 || shfi.hIcon.is_null() {
            return None;
        }

        let hicon: HICON = shfi.hIcon;
        let mut icon_info: ICONINFO = std::mem::zeroed();
        if GetIconInfo(hicon, &mut icon_info) == 0 {
            DestroyIcon(hicon);
            return None;
        }

        let hbm = if !icon_info.hbmColor.is_null() {
            icon_info.hbmColor
        } else {
            icon_info.hbmMask
        };

        let mut bm: BITMAP = std::mem::zeroed();
        if GetObjectW(
            hbm,
            std::mem::size_of::<BITMAP>() as i32,
            &mut bm as *mut _ as *mut _,
        ) == 0
        {
            if !icon_info.hbmColor.is_null() {
                DeleteObject(icon_info.hbmColor);
            }
            if !icon_info.hbmMask.is_null() {
                DeleteObject(icon_info.hbmMask);
            }
            DestroyIcon(hicon);
            return None;
        }

        let width = bm.bmWidth;
        let mut height = bm.bmHeight.abs();
        // Si solo hay máscara, la altura real es la mitad (AND + XOR).
        if icon_info.hbmColor.is_null() {
            height /= 2;
        }
        if width <= 0 || height <= 0 {
            if !icon_info.hbmColor.is_null() {
                DeleteObject(icon_info.hbmColor);
            }
            if !icon_info.hbmMask.is_null() {
                DeleteObject(icon_info.hbmMask);
            }
            DestroyIcon(hicon);
            return None;
        }

        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = width;
        bmi.bmiHeader.biHeight = -height; // top-down
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;

        let mut pixels = vec![0u8; (width as usize) * (height as usize) * 4];
        let hdc = GetDC(std::ptr::null_mut());
        let lines = GetDIBits(
            hdc,
            if !icon_info.hbmColor.is_null() {
                icon_info.hbmColor
            } else {
                icon_info.hbmMask
            },
            0,
            height as u32,
            pixels.as_mut_ptr() as *mut _,
            &mut bmi,
            DIB_RGB_COLORS,
        );
        ReleaseDC(std::ptr::null_mut(), hdc);

        if lines == 0 {
            if !icon_info.hbmColor.is_null() {
                DeleteObject(icon_info.hbmColor);
            }
            if !icon_info.hbmMask.is_null() {
                DeleteObject(icon_info.hbmMask);
            }
            DestroyIcon(hicon);
            return None;
        }

        // BGRA -> RGBA, y corrige alfa si viene todo a 0.
        let mut has_alpha = false;
        for [_, _, _, a] in pixels.as_chunks::<4>().0 {
            if *a != 0 {
                has_alpha = true;
                break;
            }
        }
        for px in pixels.as_chunks_mut::<4>().0 {
            px.swap(0, 2);
            if !has_alpha {
                px[3] = 255;
            }
        }

        if !icon_info.hbmColor.is_null() {
            DeleteObject(icon_info.hbmColor);
        }
        if !icon_info.hbmMask.is_null() {
            DeleteObject(icon_info.hbmMask);
        }
        DestroyIcon(hicon);

        Some(egui::ColorImage::from_rgba_unmultiplied(
            [width as usize, height as usize],
            &pixels,
        ))
    }
}

#[cfg(not(windows))]
fn load_icon(_path: &Path, _is_dir: bool, _extension: &str) -> Option<egui::ColorImage> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::Duration;

    #[test]
    fn icon_key_uses_dir_extension_or_path() {
        let exe = PathBuf::from(r"C:\Apps\NVIDIA_Installer.exe");
        assert_eq!(icon_key(&exe, true, ""), "__dir__");
        assert_eq!(
            icon_key(&exe, false, "EXE"),
            format!("path:{}", exe.to_string_lossy().to_lowercase())
        );
        assert_eq!(
            icon_key(Path::new(r"C:\a\b\shortcut.LNK"), false, "lnk"),
            "path:c:\\a\\b\\shortcut.lnk"
        );
        assert_eq!(icon_key(Path::new("file.TXT"), false, "TXT"), "ext:txt");
        assert_eq!(icon_key(Path::new("noext"), false, ""), "ext:");
    }

    #[test]
    fn spawn_icon_loader_dedupes_keys() {
        let (tx, rx) = std::sync::mpsc::channel();
        let req = IconRequest {
            key: "ext:txt".to_string(),
            path: PathBuf::from("does-not-matter.txt"),
            is_dir: false,
            extension: "txt".to_string(),
        };
        spawn_icon_loader(vec![req.clone(), req], tx);
        let first = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(first.0, "ext:txt");
        assert!(rx.recv_timeout(Duration::from_millis(300)).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn loads_system_icon_for_extension_and_folder() {
        let (tx, rx) = std::sync::mpsc::channel();
        spawn_icon_loader(
            vec![
                IconRequest {
                    key: "ext:txt".to_string(),
                    path: PathBuf::from(r"C:\missing\file.txt"),
                    is_dir: false,
                    extension: "txt".to_string(),
                },
                IconRequest {
                    key: "__dir__".to_string(),
                    path: PathBuf::from(r"C:\missing\folder"),
                    is_dir: true,
                    extension: String::new(),
                },
            ],
            tx,
        );

        let mut got_txt = false;
        let mut got_dir = false;
        for _ in 0..2 {
            let (key, img) = rx.recv_timeout(Duration::from_secs(5)).unwrap();
            // El icono depende del entorno Windows; lo importante es que el loader responda.
            if let Some(img) = img {
                assert!(img.size[0] > 0 && img.size[1] > 0);
            }
            match key.as_str() {
                "ext:txt" => got_txt = true,
                "__dir__" => got_dir = true,
                other => panic!("unexpected key: {other}"),
            }
        }
        assert!(got_txt && got_dir);
    }
}
