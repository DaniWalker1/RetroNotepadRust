//! Carga segura de tipografías reales instaladas en `C:\Windows\Fonts` para
//! replicar exactamente la tipografía del Bloc de notas de Windows 10
//! (Segoe UI en la interfaz y Consolas / fuentes del sistema en el editor).

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontStyleChoice {
    Normal,
    Italic,
    Bold,
    BoldItalic,
}

impl FontStyleChoice {
    pub const ALL: [Self; 4] = [Self::Normal, Self::Italic, Self::Bold, Self::BoldItalic];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Italic => "Cursiva",
            Self::Bold => "Negrita",
            Self::BoldItalic => "Negrita cursiva",
        }
    }

    fn key_suffix(self) -> &'static str {
        match self {
            Self::Normal => "regular",
            Self::Italic => "italic",
            Self::Bold => "bold",
            Self::BoldItalic => "bold_italic",
        }
    }
}

#[derive(Debug, Clone)]
pub struct FontEntry {
    pub display_name: String,
    pub family_id: String,
    pub has_italic: bool,
    pub has_bold: bool,
    pub has_bold_italic: bool,
}

struct FontCandidate {
    display_name: &'static str,
    family_id: &'static str,
    regular: &'static str,
    italic: Option<&'static str>,
    bold: Option<&'static str>,
    bold_italic: Option<&'static str>,
}

const WINDOWS_FONT_CANDIDATES: &[FontCandidate] = &[
    FontCandidate {
        display_name: "Consolas",
        family_id: "consolas",
        regular: "consola.ttf",
        italic: Some("consolai.ttf"),
        bold: Some("consolab.ttf"),
        bold_italic: Some("consolaz.ttf"),
    },
    FontCandidate {
        display_name: "Courier New",
        family_id: "courier_new",
        regular: "cour.ttf",
        italic: Some("couri.ttf"),
        bold: Some("courbd.ttf"),
        bold_italic: Some("courbi.ttf"),
    },
    FontCandidate {
        display_name: "Lucida Console",
        family_id: "lucida_console",
        regular: "lucon.ttf",
        italic: None,
        bold: None,
        bold_italic: None,
    },
    FontCandidate {
        display_name: "Segoe UI",
        family_id: "segoe_ui",
        regular: "segoeui.ttf",
        italic: Some("segoeuii.ttf"),
        bold: Some("segoeuib.ttf"),
        bold_italic: Some("segoeuiz.ttf"),
    },
    FontCandidate {
        display_name: "Arial",
        family_id: "arial",
        regular: "arial.ttf",
        italic: Some("ariali.ttf"),
        bold: Some("arialbd.ttf"),
        bold_italic: Some("arialbi.ttf"),
    },
    FontCandidate {
        display_name: "Calibri",
        family_id: "calibri",
        regular: "calibri.ttf",
        italic: Some("calibrii.ttf"),
        bold: Some("calibrib.ttf"),
        bold_italic: Some("calibriz.ttf"),
    },
    FontCandidate {
        display_name: "Cascadia Mono",
        family_id: "cascadia_mono",
        regular: "CascadiaMono.ttf",
        italic: None,
        bold: None,
        bold_italic: None,
    },
    FontCandidate {
        display_name: "Georgia",
        family_id: "georgia",
        regular: "georgia.ttf",
        italic: Some("georgiai.ttf"),
        bold: Some("georgiab.ttf"),
        bold_italic: Some("georgiaz.ttf"),
    },
    FontCandidate {
        display_name: "Tahoma",
        family_id: "tahoma",
        regular: "tahoma.ttf",
        italic: None,
        bold: Some("tahomabd.ttf"),
        bold_italic: None,
    },
    FontCandidate {
        display_name: "Times New Roman",
        family_id: "times_new_roman",
        regular: "times.ttf",
        italic: Some("timesi.ttf"),
        bold: Some("timesbd.ttf"),
        bold_italic: Some("timesbi.ttf"),
    },
    FontCandidate {
        display_name: "Trebuchet MS",
        family_id: "trebuchet_ms",
        regular: "trebuc.ttf",
        italic: Some("trebucit.ttf"),
        bold: Some("trebucbd.ttf"),
        bold_italic: Some("trebucbi.ttf"),
    },
    FontCandidate {
        display_name: "Verdana",
        family_id: "verdana",
        regular: "verdana.ttf",
        italic: Some("verdanai.ttf"),
        bold: Some("verdanab.ttf"),
        bold_italic: Some("verdanaz.ttf"),
    },
    FontCandidate {
        display_name: "Comic Sans MS",
        family_id: "comic_sans",
        regular: "comic.ttf",
        italic: Some("comici.ttf"),
        bold: Some("comicbd.ttf"),
        bold_italic: Some("comicz.ttf"),
    },
];

pub const CLASSIC_FONT_SIZES: &[u16] =
    &[8, 9, 10, 11, 12, 14, 16, 18, 20, 22, 24, 26, 28, 36, 48, 72];

#[derive(Debug, Clone)]
pub struct FontCatalog {
    pub entries: Vec<FontEntry>,
}

impl FontCatalog {
    pub fn egui_family(&self, family_id: &str, style: FontStyleChoice) -> FontFamily {
        if let Some(entry) = self.entries.iter().find(|e| e.family_id == family_id) {
            let resolved_style = match style {
                FontStyleChoice::Normal => FontStyleChoice::Normal,
                FontStyleChoice::Italic if entry.has_italic => FontStyleChoice::Italic,
                FontStyleChoice::Bold if entry.has_bold => FontStyleChoice::Bold,
                FontStyleChoice::BoldItalic if entry.has_bold_italic => FontStyleChoice::BoldItalic,
                FontStyleChoice::BoldItalic if entry.has_bold => FontStyleChoice::Bold,
                FontStyleChoice::BoldItalic if entry.has_italic => FontStyleChoice::Italic,
                _ => FontStyleChoice::Normal,
            };
            return FontFamily::Name(Arc::from(format!(
                "editor_{}_{}",
                entry.family_id,
                resolved_style.key_suffix()
            )));
        }
        FontFamily::Monospace
    }

    pub fn display_name(&self, family_id: &str) -> &str {
        self.entries
            .iter()
            .find(|e| e.family_id == family_id)
            .map(|e| e.display_name.as_str())
            .unwrap_or("Consolas")
    }
}

fn read_windows_font(file_name: &str) -> Option<Vec<u8>> {
    let win_dir = std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let path = win_dir.join("Fonts").join(file_name);
    fs::read(path).ok()
}

/// Instala las tipografías del sistema en `egui` y devuelve el catálogo disponible
/// para el cuadro de diálogo "Fuente".
pub fn install_windows_fonts(ctx: &egui::Context) -> FontCatalog {
    let mut defs = FontDefinitions::default();
    let mut entries = Vec::new();

    // 1. Tipografía de interfaz: Segoe UI (auténtica de Windows 10)
    if let Some(bytes) = read_windows_font("segoeui.ttf") {
        defs.font_data
            .insert("win10_segoe_ui".to_owned(), FontData::from_owned(bytes));
        if let Some(prop) = defs.families.get_mut(&FontFamily::Proportional) {
            prop.insert(0, "win10_segoe_ui".to_owned());
        }
    }

    // 2. Tipografía monoespaciada por defecto: Consolas
    if let Some(bytes) = read_windows_font("consola.ttf") {
        defs.font_data.insert(
            "win10_consolas_default".to_owned(),
            FontData::from_owned(bytes),
        );
        if let Some(mono) = defs.families.get_mut(&FontFamily::Monospace) {
            mono.insert(0, "win10_consolas_default".to_owned());
        }
    }

    // 3. Registrar familias para el editor y el cuadro de diálogo Fuente
    for cand in WINDOWS_FONT_CANDIDATES {
        let Some(reg_bytes) = read_windows_font(cand.regular) else {
            continue;
        };

        let reg_key = format!("editor_{}_regular", cand.family_id);
        defs.font_data
            .insert(reg_key.clone(), FontData::from_owned(reg_bytes));
        defs.families.insert(
            FontFamily::Name(Arc::from(reg_key.clone())),
            vec![reg_key.clone(), "win10_segoe_ui".to_owned()],
        );

        let mut has_italic = false;
        if let Some(file) = cand.italic {
            if let Some(bytes) = read_windows_font(file) {
                let key = format!("editor_{}_italic", cand.family_id);
                defs.font_data
                    .insert(key.clone(), FontData::from_owned(bytes));
                defs.families.insert(
                    FontFamily::Name(Arc::from(key.clone())),
                    vec![key, reg_key.clone()],
                );
                has_italic = true;
            }
        }

        let mut has_bold = false;
        if let Some(file) = cand.bold {
            if let Some(bytes) = read_windows_font(file) {
                let key = format!("editor_{}_bold", cand.family_id);
                defs.font_data
                    .insert(key.clone(), FontData::from_owned(bytes));
                defs.families.insert(
                    FontFamily::Name(Arc::from(key.clone())),
                    vec![key, reg_key.clone()],
                );
                has_bold = true;
            }
        }

        let mut has_bold_italic = false;
        if let Some(file) = cand.bold_italic {
            if let Some(bytes) = read_windows_font(file) {
                let key = format!("editor_{}_bold_italic", cand.family_id);
                defs.font_data
                    .insert(key.clone(), FontData::from_owned(bytes));
                defs.families.insert(
                    FontFamily::Name(Arc::from(key.clone())),
                    vec![key, reg_key.clone()],
                );
                has_bold_italic = true;
            }
        }

        entries.push(FontEntry {
            display_name: cand.display_name.to_owned(),
            family_id: cand.family_id.to_owned(),
            has_italic,
            has_bold,
            has_bold_italic,
        });
    }

    // Fallback si por alguna razón no se pudo leer ninguna fuente del sistema
    if entries.is_empty() {
        entries.push(FontEntry {
            display_name: "Monospace".to_owned(),
            family_id: "monospace_fallback".to_owned(),
            has_italic: false,
            has_bold: false,
            has_bold_italic: false,
        });
    }

    // Limpiar referencias a win10_segoe_ui si no se cargó
    if !defs.font_data.contains_key("win10_segoe_ui") {
        for fam in defs.families.values_mut() {
            fam.retain(|name| name != "win10_segoe_ui");
        }
    }

    ctx.set_fonts(defs);
    FontCatalog { entries }
}
