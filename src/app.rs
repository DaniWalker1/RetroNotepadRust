//! Aplicación principal `NotepadApp`: réplica fiel del Bloc de notas de Windows 10
//! escrita 100% en Rust seguro (`#![forbid(unsafe_code)]`).

use std::path::{Path, PathBuf};
use std::process::Command;

use chrono::Local;
use eframe::egui::{
    self, Align2, Color32, FontId, Frame, Id, Key, Margin, Modifiers, Pos2, Rounding, ScrollArea,
    Sense, Stroke, TextEdit, TextFormat, TextureHandle, TextureOptions, Ui, Vec2, ViewportCommand,
};
use egui::text::{CCursor, CCursorRange, LayoutJob};

use crate::dialogs::{
    show_about_dialog, show_alert_dialog, show_find_replace_dialog, show_font_dialog,
    show_goto_dialog, show_page_setup_dialog, show_save_confirm_dialog, AlertDialogState,
    DialogEvent, FindReplaceState, FontDialogState, GoToState, PageSetupConfig,
    PageSetupDialogState, SaveConfirmOutcome,
};
use crate::encoding::{read_document, write_document, DocumentEncoding, LineEnding};
use crate::fonts::{install_windows_fonts, FontCatalog, FontStyleChoice};
use crate::icon::DecodedIcon;
use crate::search::{
    char_index_of_line, char_to_byte_index, equals_query, find_next, line_col_from_char_index,
    replace_all, total_lines,
};
use crate::theme::{
    apply_windows10_style, configure_editor_scroll_visuals, ui_font, win10_menu_item,
    win10_menu_separator, WIN10_BLACK, WIN10_MENUBAR_HOVER_BG, WIN10_MENUBAR_HOVER_BORDER,
    WIN10_MENU_BG, WIN10_MENU_BORDER, WIN10_SEPARATOR, WIN10_STATUS_BG, WIN10_WHITE,
};
use crate::undo::UndoStack;

#[derive(Debug, Clone)]
enum PendingAction {
    NewDocument,
    OpenDialog,
    OpenPath(PathBuf),
    Exit,
}

pub struct NotepadApp {
    text: String,
    previous_text: String,
    current_path: Option<PathBuf>,
    is_modified: bool,
    encoding: DocumentEncoding,
    line_ending: LineEnding,

    word_wrap: bool,
    show_status_bar: bool,
    zoom_percent: i32,

    font_catalog: FontCatalog,
    editor_font_family_id: String,
    editor_font_style: FontStyleChoice,
    editor_font_size_pt: u16,

    page_setup: PageSetupConfig,
    undo: UndoStack,

    /// Última selección conocida en índices de caracteres `(inicio, fin)` (ordenados: `start <= end`).
    selection_range: (usize, usize),
    caret_char_index: usize,
    pending_selection: Option<(usize, usize)>,
    pending_scroll_line: Option<usize>,
    request_editor_focus: bool,

    // Búsqueda y diálogos
    find_replace: FindReplaceState,
    last_search_query: String,
    last_match_case: bool,
    last_wrap_around: bool,
    goto_state: GoToState,
    font_dialog: FontDialogState,
    page_setup_dialog: PageSetupDialogState,
    show_about: bool,
    show_save_confirm: bool,
    pending_action: Option<PendingAction>,
    alert: Option<AlertDialogState>,

    // Estado de ventana e icono
    last_window_title: String,
    allow_close: bool,
    icon_texture: Option<TextureHandle>,
    raw_icon: DecodedIcon,
}

impl NotepadApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        initial_file: Option<PathBuf>,
        raw_icon: DecodedIcon,
    ) -> Self {
        apply_windows10_style(&cc.egui_ctx);
        let font_catalog = install_windows_fonts(&cc.egui_ctx);

        let default_family = if font_catalog
            .entries
            .iter()
            .any(|e| e.family_id == "consolas")
        {
            "consolas".to_owned()
        } else {
            font_catalog
                .entries
                .first()
                .map(|e| e.family_id.clone())
                .unwrap_or_else(|| "consolas".to_owned())
        };

        let icon_texture = Some(cc.egui_ctx.load_texture(
            "notepad_win10_icon",
            raw_icon.to_color_image(),
            TextureOptions::NEAREST,
        ));

        let mut app = Self {
            text: String::new(),
            previous_text: String::new(),
            current_path: None,
            is_modified: false,
            encoding: DocumentEncoding::Utf8,
            line_ending: LineEnding::Windows,

            word_wrap: false,
            show_status_bar: true,
            zoom_percent: 100,

            font_catalog,
            editor_font_family_id: default_family.clone(),
            editor_font_style: FontStyleChoice::Normal,
            editor_font_size_pt: 11,

            page_setup: PageSetupConfig::default(),
            undo: UndoStack::new(),

            selection_range: (0, 0),
            caret_char_index: 0,
            pending_selection: None,
            pending_scroll_line: None,
            request_editor_focus: true,

            find_replace: FindReplaceState::new(),
            last_search_query: String::new(),
            last_match_case: false,
            last_wrap_around: true,
            goto_state: GoToState::default(),
            font_dialog: FontDialogState {
                selected_family_id: default_family,
                ..FontDialogState::default()
            },
            page_setup_dialog: PageSetupDialogState::default(),
            show_about: false,
            show_save_confirm: false,
            pending_action: None,
            alert: None,

            last_window_title: String::new(),
            allow_close: false,
            icon_texture,
            raw_icon,
        };

        if let Some(path) = initial_file {
            if path.exists() {
                app.open_file_from_path(&path);
            }
        }

        app
    }

    fn editor_id() -> Id {
        Id::new("win10_notepad_main_editor")
    }

    fn document_name(&self) -> String {
        self.current_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| "Sin título".to_owned())
    }

    fn sync_window_title(&mut self, ctx: &egui::Context) {
        let prefix = if self.is_modified { "*" } else { "" };
        let title = format!("{prefix}{}: Bloc de notas", self.document_name());
        if title != self.last_window_title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.last_window_title = title;
        }
    }

    fn editor_font_id(&self) -> FontId {
        let base_px = f32::from(self.editor_font_size_pt) * (96.0 / 72.0);
        let scaled_px = (base_px * (self.zoom_percent as f32 / 100.0)).clamp(5.0, 220.0);
        let family = self
            .font_catalog
            .egui_family(&self.editor_font_family_id, self.editor_font_style);
        FontId::new(scaled_px, family)
    }

    fn has_modal_open(&self) -> bool {
        self.show_save_confirm
            || self.goto_state.open
            || self.font_dialog.open
            || self.page_setup_dialog.open
            || self.show_about
            || self.alert.is_some()
    }

    fn selected_text(&self) -> String {
        let (a, b) = self.selection_range;
        if a >= b {
            return String::new();
        }
        let start_b = char_to_byte_index(&self.text, a);
        let end_b = char_to_byte_index(&self.text, b);
        self.text[start_b..end_b].to_owned()
    }

    fn has_selection(&self) -> bool {
        self.selection_range.1 > self.selection_range.0
    }

    fn replace_selection(&mut self, replacement: &str) {
        let (a, b) = self.selection_range;
        let prev = self.text.clone();
        self.undo.push_atomic(prev, self.caret_char_index);

        let start_b = char_to_byte_index(&self.text, a);
        let end_b = char_to_byte_index(&self.text, b);
        self.text.replace_range(start_b..end_b, replacement);

        let new_pos = a + replacement.chars().count();
        self.previous_text = self.text.clone();
        self.is_modified = true;
        self.selection_range = (new_pos, new_pos);
        self.caret_char_index = new_pos;
        self.pending_selection = Some((new_pos, new_pos));
        self.request_editor_focus = true;
    }

    fn request_or_execute(&mut self, action: PendingAction, ctx: &egui::Context) {
        if self.is_modified {
            self.pending_action = Some(action);
            self.show_save_confirm = true;
        } else {
            self.execute_pending_action(action, ctx);
        }
    }

    fn execute_pending_action(&mut self, action: PendingAction, ctx: &egui::Context) {
        match action {
            PendingAction::NewDocument => {
                self.text.clear();
                self.previous_text.clear();
                self.current_path = None;
                self.is_modified = false;
                self.encoding = DocumentEncoding::Utf8;
                self.line_ending = LineEnding::Windows;
                self.undo.clear();
                self.selection_range = (0, 0);
                self.caret_char_index = 0;
                self.pending_selection = Some((0, 0));
                self.request_editor_focus = true;
            }
            PendingAction::OpenDialog => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Abrir")
                    .add_filter("Documentos de texto (*.txt)", &["txt"])
                    .add_filter("Todos los archivos (*.*)", &["*"])
                    .pick_file()
                {
                    self.open_file_from_path(&path);
                }
            }
            PendingAction::OpenPath(path) => {
                self.open_file_from_path(&path);
            }
            PendingAction::Exit => {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    fn open_file_from_path(&mut self, path: &Path) {
        match read_document(path) {
            Ok(doc) => {
                self.text = doc.content;
                self.encoding = doc.encoding;
                self.line_ending = doc.line_ending;
                self.current_path = Some(path.to_path_buf());
                self.undo.clear();

                if doc.is_dot_log {
                    // Comportamiento clásico de Windows 10 Notepad para archivos `.LOG`
                    let stamp = Local::now().format("%H:%M %d/%m/%Y").to_string();
                    if !self.text.ends_with('\n') {
                        self.text.push('\n');
                    }
                    self.text.push_str(&stamp);
                    self.text.push('\n');
                    self.is_modified = true;
                    let end = self.text.chars().count();
                    self.selection_range = (end, end);
                    self.caret_char_index = end;
                    self.pending_selection = Some((end, end));
                    self.pending_scroll_line = Some(total_lines(&self.text));
                } else {
                    self.is_modified = false;
                    self.selection_range = (0, 0);
                    self.caret_char_index = 0;
                    self.pending_selection = Some((0, 0));
                    self.pending_scroll_line = Some(1);
                }

                self.previous_text = self.text.clone();
                self.request_editor_focus = true;
            }
            Err(err) => {
                self.alert = Some(AlertDialogState {
                    title: "Bloc de notas".to_owned(),
                    message: format!("No se pudo abrir el archivo:\n{err}"),
                    is_error: true,
                });
            }
        }
    }

    fn save_file(&mut self) -> bool {
        let Some(path) = self.current_path.clone() else {
            return self.save_file_as();
        };

        match write_document(&path, &self.text, self.encoding, self.line_ending) {
            Ok(()) => {
                self.is_modified = false;
                true
            }
            Err(err) => {
                self.alert = Some(AlertDialogState {
                    title: "Bloc de notas".to_owned(),
                    message: format!("Error al guardar el archivo:\n{err}"),
                    is_error: true,
                });
                false
            }
        }
    }

    fn save_file_as(&mut self) -> bool {
        let default_name = self
            .current_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("*.txt");

        let mut dialog = rfd::FileDialog::new()
            .set_title("Guardar como")
            .add_filter("Documentos de texto (*.txt)", &["txt"])
            .add_filter("Todos los archivos (*.*)", &["*"]);

        if default_name != "*.txt" {
            dialog = dialog.set_file_name(default_name);
        }

        if let Some(mut path) = dialog.save_file() {
            if path.extension().is_none() {
                path.set_extension("txt");
            }
            self.current_path = Some(path);
            return self.save_file();
        }

        false
    }

    fn open_new_window(&mut self) {
        match std::env::current_exe() {
            Ok(exe) => {
                if let Err(err) = Command::new(exe).spawn() {
                    self.alert = Some(AlertDialogState {
                        title: "Bloc de notas".to_owned(),
                        message: format!("No se pudo abrir una nueva ventana:\n{err}"),
                        is_error: true,
                    });
                }
            }
            Err(err) => {
                self.alert = Some(AlertDialogState {
                    title: "Bloc de notas".to_owned(),
                    message: format!("No se pudo localizar el ejecutable:\n{err}"),
                    is_error: true,
                });
            }
        }
    }

    fn print_document(&mut self) {
        let temp_path = std::env::temp_dir().join("retro_notepad_rust_print.txt");
        if let Err(err) = write_document(&temp_path, &self.text, DocumentEncoding::Utf8Bom, LineEnding::Windows) {
            self.alert = Some(AlertDialogState {
                title: "Bloc de notas - Imprimir".to_owned(),
                message: format!("No se pudo preparar el documento para imprimir:\n{err}"),
                is_error: true,
            });
            return;
        }

        let path_str = temp_path.to_string_lossy().replace('\'', "''");
        let ps_cmd = format!("Start-Process -FilePath '{path_str}' -Verb Print");

        if let Err(err) = Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_cmd])
            .spawn()
        {
            self.alert = Some(AlertDialogState {
                title: "Bloc de notas - Imprimir".to_owned(),
                message: format!("No se pudo iniciar la impresión:\n{err}"),
                is_error: true,
            });
        }
    }

    fn open_url(&mut self, url: &str) {
        if let Err(err) = Command::new("cmd").args(["/C", "start", "", url]).spawn() {
            self.alert = Some(AlertDialogState {
                title: "Bloc de notas".to_owned(),
                message: format!("No se pudo abrir el enlace:\n{err}"),
                is_error: true,
            });
        }
    }

    fn search_with_bing(&mut self) {
        let selected = self.selected_text();
        let trimmed = selected.trim();
        if trimmed.is_empty() {
            return;
        }
        let encoded = percent_encode(trimmed);
        let url = format!("https://www.bing.com/search?q={encoded}");
        self.open_url(&url);
    }

    fn perform_undo(&mut self) {
        if let Some(snap) = self.undo.undo(self.text.clone(), self.caret_char_index) {
            self.text = snap.text;
            self.previous_text = self.text.clone();
            self.is_modified = true;
            let pos = snap.cursor_char.min(self.text.chars().count());
            self.selection_range = (pos, pos);
            self.caret_char_index = pos;
            self.pending_selection = Some((pos, pos));
            self.request_editor_focus = true;
        }
    }

    fn perform_redo(&mut self) {
        if let Some(snap) = self.undo.redo(self.text.clone(), self.caret_char_index) {
            self.text = snap.text;
            self.previous_text = self.text.clone();
            self.is_modified = true;
            let pos = snap.cursor_char.min(self.text.chars().count());
            self.selection_range = (pos, pos);
            self.caret_char_index = pos;
            self.pending_selection = Some((pos, pos));
            self.request_editor_focus = true;
        }
    }

    fn perform_cut(&mut self) {
        let sel = self.selected_text();
        if sel.is_empty() {
            return;
        }
        if let Ok(mut cb) = arboard::Clipboard::new() {
            let _ = cb.set_text(sel);
        }
        self.replace_selection("");
    }

    fn perform_copy(&self) {
        let sel = self.selected_text();
        if sel.is_empty() {
            return;
        }
        if let Ok(mut cb) = arboard::Clipboard::new() {
            let _ = cb.set_text(sel);
        }
    }

    fn perform_paste(&mut self) {
        if let Ok(mut cb) = arboard::Clipboard::new() {
            if let Ok(raw) = cb.get_text() {
                let normalized = crate::encoding::normalize_to_lf(&raw);
                self.replace_selection(&normalized);
            }
        }
    }

    fn perform_delete(&mut self) {
        if self.has_selection() {
            self.replace_selection("");
        } else {
            let total_chars = self.text.chars().count();
            if self.caret_char_index < total_chars {
                self.selection_range = (self.caret_char_index, self.caret_char_index + 1);
                self.replace_selection("");
            }
        }
    }

    fn perform_select_all(&mut self) {
        let len = self.text.chars().count();
        self.selection_range = (0, len);
        self.caret_char_index = len;
        self.pending_selection = Some((0, len));
        self.request_editor_focus = true;
    }

    fn insert_time_date(&mut self) {
        let stamp = Local::now().format("%H:%M %d/%m/%Y").to_string();
        self.replace_selection(&stamp);
    }

    fn open_find_dialog(&mut self, replace_mode: bool) {
        let selected = self.selected_text();
        if !selected.is_empty() && !selected.contains('\n') {
            self.find_replace.query = selected;
        } else if self.find_replace.query.is_empty() && !self.last_search_query.is_empty() {
            self.find_replace.query = self.last_search_query.clone();
        }
        self.find_replace.replace_mode = replace_mode;
        self.find_replace.open = true;
        self.find_replace.request_focus = true;
    }

    fn open_goto_dialog(&mut self) {
        let (line, _) = line_col_from_char_index(&self.text, self.caret_char_index);
        self.goto_state.max_lines = total_lines(&self.text);
        self.goto_state.input = line.to_string();
        self.goto_state.open = true;
        self.goto_state.request_focus = true;
    }

    fn open_font_dialog(&mut self) {
        self.font_dialog.selected_family_id = self.editor_font_family_id.clone();
        self.font_dialog.selected_style = self.editor_font_style;
        self.font_dialog.selected_size_pt = self.editor_font_size_pt;
        self.font_dialog.size_input = self.editor_font_size_pt.to_string();
        self.font_dialog.open = true;
    }

    fn open_page_setup_dialog(&mut self) {
        self.page_setup_dialog.draft = self.page_setup.clone();
        self.page_setup_dialog.open = true;
    }

    fn perform_find(
        &mut self,
        query: &str,
        match_case: bool,
        wrap_around: bool,
        search_down: bool,
        show_not_found: bool,
    ) -> bool {
        self.last_search_query = query.to_owned();
        self.last_match_case = match_case;
        self.last_wrap_around = wrap_around;

        if let Some(m) = find_next(
            &self.text,
            query,
            self.selection_range.0,
            self.selection_range.1,
            match_case,
            wrap_around,
            search_down,
        ) {
            self.selection_range = (m.start_char, m.end_char);
            self.caret_char_index = m.end_char;
            self.pending_selection = Some((m.start_char, m.end_char));
            let (line, _) = line_col_from_char_index(&self.text, m.start_char);
            self.pending_scroll_line = Some(line);
            self.request_editor_focus = true;
            true
        } else {
            if show_not_found {
                self.alert = Some(AlertDialogState {
                    title: "Bloc de notas".to_owned(),
                    message: format!("No se encuentra \"{query}\""),
                    is_error: false,
                });
            }
            false
        }
    }

    fn perform_replace_one(
        &mut self,
        query: &str,
        replacement: &str,
        match_case: bool,
        wrap_around: bool,
    ) {
        let sel = self.selected_text();
        if !sel.is_empty() && equals_query(&sel, query, match_case) {
            self.replace_selection(replacement);
        }
        self.perform_find(query, match_case, wrap_around, true, true);
    }

    fn perform_replace_all(&mut self, query: &str, replacement: &str, match_case: bool) {
        let (new_text, count) = replace_all(&self.text, query, replacement, match_case);
        if count > 0 {
            self.undo.push_atomic(self.text.clone(), self.caret_char_index);
            self.text = new_text;
            self.previous_text = self.text.clone();
            self.is_modified = true;
            let len = self.text.chars().count();
            let pos = self.caret_char_index.min(len);
            self.selection_range = (pos, pos);
            self.caret_char_index = pos;
            self.pending_selection = Some((pos, pos));
            self.request_editor_focus = true;
        } else {
            self.alert = Some(AlertDialogState {
                title: "Bloc de notas".to_owned(),
                message: format!("No se encuentra \"{query}\""),
                is_error: false,
            });
        }
    }

    fn go_to_line(&mut self, line_1_based: usize) {
        if let Some(char_idx) = char_index_of_line(&self.text, line_1_based) {
            self.selection_range = (char_idx, char_idx);
            self.caret_char_index = char_idx;
            self.pending_selection = Some((char_idx, char_idx));
            self.pending_scroll_line = Some(line_1_based);
            self.request_editor_focus = true;
        }
    }

    fn set_zoom(&mut self, percent: i32) {
        self.zoom_percent = percent.clamp(10, 500);
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if self.has_modal_open() {
            return;
        }

        // Ctrl + Rueda del ratón para zoom
        let zoom_scroll = ctx.input(|i| {
            if i.modifiers.ctrl {
                i.raw_scroll_delta.y
            } else {
                0.0
            }
        });
        if zoom_scroll > 0.0 {
            self.set_zoom(self.zoom_percent + 10);
        } else if zoom_scroll < 0.0 {
            self.set_zoom(self.zoom_percent - 10);
        }

        // Atajos de teclado globales (consumiendo para evitar conflictos)
        let mut cmd_new = false;
        let mut cmd_new_window = false;
        let mut cmd_open = false;
        let mut cmd_save = false;
        let mut cmd_save_as = false;
        let mut cmd_print = false;
        let mut cmd_undo = false;
        let mut cmd_redo = false;
        let mut cmd_bing = false;
        let mut cmd_find = false;
        let mut cmd_find_next = false;
        let mut cmd_find_prev = false;
        let mut cmd_replace = false;
        let mut cmd_goto = false;
        let mut cmd_time_date = false;
        let mut cmd_zoom_in = false;
        let mut cmd_zoom_out = false;
        let mut cmd_zoom_reset = false;

        ctx.input_mut(|i| {
            let ctrl_only = Modifiers::CTRL;
            let ctrl_shift = Modifiers::CTRL | Modifiers::SHIFT;

            if i.consume_key(ctrl_shift, Key::N) {
                cmd_new_window = true;
            } else if i.consume_key(ctrl_only, Key::N) {
                cmd_new = true;
            }

            if i.consume_key(ctrl_only, Key::O) {
                cmd_open = true;
            }

            if i.consume_key(ctrl_shift, Key::S) {
                cmd_save_as = true;
            } else if i.consume_key(ctrl_only, Key::S) {
                cmd_save = true;
            }

            if i.consume_key(ctrl_only, Key::P) {
                cmd_print = true;
            }

            if !self.find_replace.open {
                if i.consume_key(ctrl_only, Key::Z) {
                    cmd_undo = true;
                }
                if i.consume_key(ctrl_only, Key::Y) {
                    cmd_redo = true;
                }
            }

            if i.consume_key(ctrl_only, Key::E) {
                cmd_bing = true;
            }
            if i.consume_key(ctrl_only, Key::F) || i.consume_key(ctrl_only, Key::B) {
                cmd_find = true;
            }
            if i.consume_key(Modifiers::SHIFT, Key::F3) {
                cmd_find_prev = true;
            } else if i.consume_key(Modifiers::NONE, Key::F3) {
                cmd_find_next = true;
            }
            if i.consume_key(ctrl_only, Key::H) || i.consume_key(ctrl_only, Key::R) {
                cmd_replace = true;
            }
            if i.consume_key(ctrl_only, Key::G) || i.consume_key(ctrl_only, Key::T) {
                cmd_goto = true;
            }
            if i.consume_key(Modifiers::NONE, Key::F5) {
                cmd_time_date = true;
            }

            if i.consume_key(ctrl_only, Key::Plus) || i.consume_key(ctrl_only, Key::Equals) {
                cmd_zoom_in = true;
            }
            if i.consume_key(ctrl_only, Key::Minus) {
                cmd_zoom_out = true;
            }
            if i.consume_key(ctrl_only, Key::Num0) {
                cmd_zoom_reset = true;
            }
        });

        if cmd_new {
            self.request_or_execute(PendingAction::NewDocument, ctx);
        }
        if cmd_new_window {
            self.open_new_window();
        }
        if cmd_open {
            self.request_or_execute(PendingAction::OpenDialog, ctx);
        }
        if cmd_save {
            self.save_file();
        }
        if cmd_save_as {
            self.save_file_as();
        }
        if cmd_print {
            self.print_document();
        }
        if cmd_undo {
            self.perform_undo();
        }
        if cmd_redo {
            self.perform_redo();
        }
        if cmd_bing {
            self.search_with_bing();
        }
        if cmd_find {
            self.open_find_dialog(false);
        }
        if cmd_find_next {
            if !self.last_search_query.is_empty() {
                let q = self.last_search_query.clone();
                self.perform_find(&q, self.last_match_case, self.last_wrap_around, true, true);
            } else {
                self.open_find_dialog(false);
            }
        }
        if cmd_find_prev {
            if !self.last_search_query.is_empty() {
                let q = self.last_search_query.clone();
                self.perform_find(&q, self.last_match_case, self.last_wrap_around, false, true);
            } else {
                self.open_find_dialog(false);
            }
        }
        if cmd_replace {
            self.open_find_dialog(true);
        }
        if cmd_goto && !self.text.is_empty() {
            self.open_goto_dialog();
        }
        if cmd_time_date {
            self.insert_time_date();
        }
        if cmd_zoom_in {
            self.set_zoom(self.zoom_percent + 10);
        }
        if cmd_zoom_out {
            self.set_zoom(self.zoom_percent - 10);
        }
        if cmd_zoom_reset {
            self.set_zoom(100);
        }
    }

    fn handle_drag_and_drop(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if let Some(first_path) = dropped.into_iter().next() {
            self.request_or_execute(PendingAction::OpenPath(first_path), ctx);
        }
    }

    fn render_menu_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("win10_notepad_menubar")
            .exact_height(22.0)
            .frame(
                Frame::none()
                    .fill(WIN10_WHITE)
                    .inner_margin(Margin::symmetric(2.0, 0.0)),
            )
            .show(ctx, |ui| {
                // Estilo clásico de menús desplegables Windows 10
                let v = ui.visuals_mut();
                v.window_fill = WIN10_MENU_BG;
                v.window_stroke = Stroke::new(1.0_f32, WIN10_MENU_BORDER);
                v.widgets.inactive.bg_fill = Color32::TRANSPARENT;
                v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                v.widgets.inactive.bg_stroke = Stroke::NONE;
                v.widgets.hovered.bg_fill = WIN10_MENUBAR_HOVER_BG;
                v.widgets.hovered.weak_bg_fill = WIN10_MENUBAR_HOVER_BG;
                v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, WIN10_MENUBAR_HOVER_BORDER);
                v.widgets.open.bg_fill = WIN10_MENUBAR_HOVER_BG;
                v.widgets.open.weak_bg_fill = WIN10_MENUBAR_HOVER_BG;
                v.widgets.open.bg_stroke = Stroke::new(1.0_f32, WIN10_MENUBAR_HOVER_BORDER);

                ui.spacing_mut().button_padding = Vec2::new(6.0, 2.0);
                ui.spacing_mut().item_spacing = Vec2::new(1.0, 0.0);

                egui::menu::bar(ui, |ui| {
                    // 1. ARCHIVO
                    ui.menu_button("Archivo", |ui| {
                        ui.set_min_width(245.0);
                        if win10_menu_item(ui, "Nuevo", "Ctrl+N", true, None) {
                            self.request_or_execute(PendingAction::NewDocument, ctx);
                        }
                        if win10_menu_item(ui, "Nueva ventana", "Ctrl+Mayús+N", true, None) {
                            self.open_new_window();
                        }
                        if win10_menu_item(ui, "Abrir...", "Ctrl+O", true, None) {
                            self.request_or_execute(PendingAction::OpenDialog, ctx);
                        }
                        if win10_menu_item(ui, "Guardar", "Ctrl+S", true, None) {
                            self.save_file();
                        }
                        if win10_menu_item(ui, "Guardar como...", "Ctrl+Mayús+S", true, None) {
                            self.save_file_as();
                        }
                        win10_menu_separator(ui);
                        if win10_menu_item(ui, "Configurar página...", "", true, None) {
                            self.open_page_setup_dialog();
                        }
                        if win10_menu_item(ui, "Imprimir...", "Ctrl+P", true, None) {
                            self.print_document();
                        }
                        win10_menu_separator(ui);
                        if win10_menu_item(ui, "Salir", "", true, None) {
                            self.request_or_execute(PendingAction::Exit, ctx);
                        }
                    });

                    // 2. EDICIÓN
                    ui.menu_button("Edición", |ui| {
                        ui.set_min_width(255.0);
                        let has_sel = self.has_selection();
                        let has_text = !self.text.is_empty();
                        let has_search = !self.last_search_query.is_empty();

                        if win10_menu_item(ui, "Deshacer", "Ctrl+Z", self.undo.can_undo(), None) {
                            self.perform_undo();
                        }
                        win10_menu_separator(ui);
                        if win10_menu_item(ui, "Cortar", "Ctrl+X", has_sel, None) {
                            self.perform_cut();
                        }
                        if win10_menu_item(ui, "Copiar", "Ctrl+C", has_sel, None) {
                            self.perform_copy();
                        }
                        if win10_menu_item(ui, "Pegar", "Ctrl+V", true, None) {
                            self.perform_paste();
                        }
                        if win10_menu_item(ui, "Eliminar", "Supr", has_sel, None) {
                            self.perform_delete();
                        }
                        win10_menu_separator(ui);
                        if win10_menu_item(ui, "Búsqueda con Bing...", "Ctrl+E", has_sel, None) {
                            self.search_with_bing();
                        }
                        if win10_menu_item(ui, "Buscar...", "Ctrl+F", has_text, None) {
                            self.open_find_dialog(false);
                        }
                        if win10_menu_item(
                            ui,
                            "Buscar siguiente",
                            "F3",
                            has_text && has_search,
                            None,
                        ) {
                            let q = self.last_search_query.clone();
                            self.perform_find(
                                &q,
                                self.last_match_case,
                                self.last_wrap_around,
                                true,
                                true,
                            );
                        }
                        if win10_menu_item(
                            ui,
                            "Buscar anterior",
                            "Mayús+F3",
                            has_text && has_search,
                            None,
                        ) {
                            let q = self.last_search_query.clone();
                            self.perform_find(
                                &q,
                                self.last_match_case,
                                self.last_wrap_around,
                                false,
                                true,
                            );
                        }
                        if win10_menu_item(ui, "Reemplazar...", "Ctrl+H", true, None) {
                            self.open_find_dialog(true);
                        }
                        if win10_menu_item(ui, "Ir a...", "Ctrl+G", has_text, None) {
                            self.open_goto_dialog();
                        }
                        win10_menu_separator(ui);
                        if win10_menu_item(ui, "Seleccionar todo", "Ctrl+A", true, None) {
                            self.perform_select_all();
                        }
                        if win10_menu_item(ui, "Hora y fecha", "F5", true, None) {
                            self.insert_time_date();
                        }
                    });

                    // 3. FORMATO
                    ui.menu_button("Formato", |ui| {
                        ui.set_min_width(195.0);
                        if win10_menu_item(
                            ui,
                            "Ajuste de línea",
                            "",
                            true,
                            Some(self.word_wrap),
                        ) {
                            self.word_wrap = !self.word_wrap;
                        }
                        if win10_menu_item(ui, "Fuente...", "", true, None) {
                            self.open_font_dialog();
                        }
                    });

                    // 4. VER
                    ui.menu_button("Ver", |ui| {
                        ui.set_min_width(210.0);
                        ui.menu_button("    Zoom", |ui| {
                            ui.set_min_width(250.0);
                            if win10_menu_item(ui, "Acercar", "Ctrl+Signo más", true, None) {
                                self.set_zoom(self.zoom_percent + 10);
                            }
                            if win10_menu_item(ui, "Alejar", "Ctrl+Signo menos", true, None) {
                                self.set_zoom(self.zoom_percent - 10);
                            }
                            if win10_menu_item(
                                ui,
                                "Restaurar zoom predeterminado",
                                "Ctrl+0",
                                true,
                                None,
                            ) {
                                self.set_zoom(100);
                            }
                        });
                        if win10_menu_item(
                            ui,
                            "Barra de estado",
                            "",
                            true,
                            Some(self.show_status_bar),
                        ) {
                            self.show_status_bar = !self.show_status_bar;
                        }
                    });

                    // 5. AYUDA
                    ui.menu_button("Ayuda", |ui| {
                        ui.set_min_width(215.0);
                        if win10_menu_item(ui, "Ver la Ayuda", "", true, None) {
                            self.open_url("https://go.microsoft.com/fwlink/?LinkId=834783");
                        }
                        if win10_menu_item(ui, "Enviar comentarios", "", true, None) {
                            self.open_url("https://go.microsoft.com/fwlink/?LinkId=837447");
                        }
                        win10_menu_separator(ui);
                        if win10_menu_item(ui, "Acerca del Bloc de notas", "", true, None) {
                            self.show_about = true;
                        }
                    });
                });

                // Línea inferior fina estilo Windows 10
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        Pos2::new(rect.left() - 2.0, rect.bottom()),
                        Pos2::new(rect.right() + 2.0, rect.bottom()),
                    ],
                    Stroke::new(1.0_f32, Color32::from_rgb(240, 240, 240)),
                );
            });
    }

    fn render_status_bar(&mut self, ctx: &egui::Context) {
        if !self.show_status_bar {
            return;
        }

        let (line, col) = line_col_from_char_index(&self.text, self.caret_char_index);
        let pos_text = format!("Lín. {line}, Col. {col}");
        let zoom_text = format!("{}%", self.zoom_percent);

        egui::TopBottomPanel::bottom("win10_notepad_statusbar")
            .exact_height(22.0)
            .frame(
                Frame::none()
                    .fill(WIN10_STATUS_BG)
                    .inner_margin(Margin::ZERO),
            )
            .show(ctx, |ui| {
                let panel_rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        Pos2::new(panel_rect.left(), panel_rect.top()),
                        Pos2::new(panel_rect.right(), panel_rect.top()),
                    ],
                    Stroke::new(1.0_f32, WIN10_SEPARATOR),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;

                    // Panel 4: Codificación (clic opcional para cambiar codificación)
                    let enc_resp = status_panel_cell(ui, self.encoding.display_name(), 118.0, true);
                    enc_resp.context_menu(|ui| {
                        self.encoding_picker_menu(ui);
                    });
                    if enc_resp.clicked() {
                        self.encoding = match self.encoding {
                            DocumentEncoding::Utf8 => DocumentEncoding::Utf8Bom,
                            DocumentEncoding::Utf8Bom => DocumentEncoding::Utf16Le,
                            DocumentEncoding::Utf16Le => DocumentEncoding::Utf16Be,
                            DocumentEncoding::Utf16Be => DocumentEncoding::Ansi,
                            DocumentEncoding::Ansi => DocumentEncoding::Utf8,
                        };
                        self.is_modified = true;
                    }

                    // Panel 3: Fin de línea
                    let eol_resp =
                        status_panel_cell(ui, self.line_ending.display_name(), 118.0, true);
                    eol_resp.context_menu(|ui| {
                        self.line_ending_picker_menu(ui);
                    });
                    if eol_resp.clicked() {
                        self.line_ending = match self.line_ending {
                            LineEnding::Windows => LineEnding::Unix,
                            LineEnding::Unix => LineEnding::Macintosh,
                            LineEnding::Macintosh => LineEnding::Windows,
                        };
                        self.is_modified = true;
                    }

                    // Panel 2: Zoom
                    let zoom_resp = status_panel_cell(ui, &zoom_text, 54.0, true);
                    if zoom_resp.double_clicked() {
                        self.set_zoom(100);
                    }

                    // Panel 1: Posición Lín., Col.
                    let _ = status_panel_cell(ui, &pos_text, 140.0, false);
                });
            });
    }

    fn encoding_picker_menu(&mut self, ui: &mut Ui) {
        let all = [
            DocumentEncoding::Utf8,
            DocumentEncoding::Utf8Bom,
            DocumentEncoding::Utf16Le,
            DocumentEncoding::Utf16Be,
            DocumentEncoding::Ansi,
        ];
        for enc in all {
            if win10_menu_item(ui, enc.display_name(), "", true, Some(self.encoding == enc)) {
                self.encoding = enc;
                self.is_modified = true;
            }
        }
    }

    fn line_ending_picker_menu(&mut self, ui: &mut Ui) {
        let all = [LineEnding::Windows, LineEnding::Unix, LineEnding::Macintosh];
        for eol in all {
            if win10_menu_item(
                ui,
                eol.display_name(),
                "",
                true,
                Some(self.line_ending == eol),
            ) {
                self.line_ending = eol;
                self.is_modified = true;
            }
        }
    }

    fn render_editor(&mut self, ctx: &egui::Context) {
        let editor_id = Self::editor_id();
        let font_id = self.editor_font_id();
        let word_wrap = self.word_wrap;
        let row_height = font_id.size * 1.25;

        egui::CentralPanel::default()
            .frame(Frame::none().fill(WIN10_WHITE).inner_margin(Margin::ZERO))
            .show(ctx, |ui| {
                configure_editor_scroll_visuals(ui);

                let avail = ui.available_size();
                let mut scroll = if word_wrap {
                    ScrollArea::vertical()
                        .id_salt("win10_editor_scroll_wrap")
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                } else {
                    ScrollArea::both()
                        .id_salt("win10_editor_scroll_nowrap")
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                };

                if let Some(target_line) = self.pending_scroll_line.take() {
                    let y = (target_line.saturating_sub(3) as f32) * row_height;
                    scroll = scroll.vertical_scroll_offset(y.max(0.0));
                }

                scroll.auto_shrink([false, false]).show(ui, |ui| {
                    Frame::none()
                        .fill(WIN10_WHITE)
                        .inner_margin(Margin {
                            left: 4.0,
                            right: 4.0,
                            top: 2.0,
                            bottom: 4.0,
                        })
                        .show(ui, |ui| {
                            let min_editor_size = Vec2::new(
                                (avail.x - 22.0).max(120.0),
                                (avail.y - 22.0).max(120.0),
                            );

                            let mut layouter = |ui: &Ui, text_str: &str, wrap_width: f32| {
                                let mut job = LayoutJob::default();
                                job.wrap.max_width = if word_wrap {
                                    wrap_width
                                } else {
                                    f32::INFINITY
                                };
                                job.append(
                                    text_str,
                                    0.0,
                                    TextFormat {
                                        font_id: font_id.clone(),
                                        color: WIN10_BLACK,
                                        ..Default::default()
                                    },
                                );
                                ui.fonts(|f| f.layout_job(job))
                            };

                            let output = TextEdit::multiline(&mut self.text)
                                .id(editor_id)
                                .frame(false)
                                .lock_focus(true)
                                .font(font_id.clone())
                                .text_color(WIN10_BLACK)
                                .min_size(min_editor_size)
                                .desired_width(if word_wrap {
                                    min_editor_size.x
                                } else {
                                    f32::INFINITY
                                })
                                .layouter(&mut layouter)
                                .show(ui);

                            // Aplicar selección programática (Buscar, Reemplazar, Ir a, Deshacer, etc.)
                            if let Some((start, end)) = self.pending_selection.take() {
                                let mut state = output.state;
                                state.cursor.set_char_range(Some(CCursorRange::two(
                                    CCursor::new(start),
                                    CCursor::new(end),
                                )));
                                state.store(ctx, editor_id);
                            } else if let Some(range) = output.cursor_range {
                                let [a, b] = range.sorted_cursors();
                                self.selection_range = (a.ccursor.index, b.ccursor.index);
                                self.caret_char_index = range.primary.ccursor.index;
                            }

                            if self.request_editor_focus && !self.has_modal_open() {
                                output.response.request_focus();
                                self.request_editor_focus = false;
                            }

                            // Detectar edición interactiva del usuario
                            if output.response.changed() && self.text != self.previous_text {
                                let prev = std::mem::replace(
                                    &mut self.previous_text,
                                    self.text.clone(),
                                );
                                self.undo.push_typing(prev, self.caret_char_index);
                                self.is_modified = true;
                            }

                            // Menú contextual clic derecho estilo Windows 10 Notepad
                            output.response.context_menu(|ui| {
                                ui.set_min_width(210.0);
                                let has_sel = self.has_selection();

                                if win10_menu_item(
                                    ui,
                                    "Deshacer",
                                    "",
                                    self.undo.can_undo(),
                                    None,
                                ) {
                                    self.perform_undo();
                                }
                                win10_menu_separator(ui);
                                if win10_menu_item(ui, "Cortar", "", has_sel, None) {
                                    self.perform_cut();
                                }
                                if win10_menu_item(ui, "Copiar", "", has_sel, None) {
                                    self.perform_copy();
                                }
                                if win10_menu_item(ui, "Pegar", "", true, None) {
                                    self.perform_paste();
                                }
                                if win10_menu_item(ui, "Eliminar", "", has_sel, None) {
                                    self.perform_delete();
                                }
                                win10_menu_separator(ui);
                                if win10_menu_item(ui, "Seleccionar todo", "", true, None) {
                                    self.perform_select_all();
                                }
                                win10_menu_separator(ui);
                                if win10_menu_item(ui, "Búsqueda con Bing...", "", has_sel, None) {
                                    self.search_with_bing();
                                }
                            });
                        });
                });
            });
    }

    fn process_dialog_events(&mut self, events: Vec<DialogEvent>, ctx: &egui::Context) {
        for ev in events {
            match ev {
                DialogEvent::SaveConfirm(outcome) => {
                    self.show_save_confirm = false;
                    let action = self.pending_action.take();
                    match outcome {
                        SaveConfirmOutcome::Save => {
                            if self.save_file() {
                                if let Some(act) = action {
                                    self.execute_pending_action(act, ctx);
                                }
                            }
                        }
                        SaveConfirmOutcome::DontSave => {
                            if let Some(act) = action {
                                self.execute_pending_action(act, ctx);
                            }
                        }
                        SaveConfirmOutcome::Cancel => {
                            self.request_editor_focus = true;
                        }
                    }
                }
                DialogEvent::FindNext {
                    query,
                    match_case,
                    wrap_around,
                    search_down,
                } => {
                    self.perform_find(&query, match_case, wrap_around, search_down, true);
                }
                DialogEvent::ReplaceOne {
                    query,
                    replacement,
                    match_case,
                    wrap_around,
                } => {
                    self.perform_replace_one(&query, &replacement, match_case, wrap_around);
                }
                DialogEvent::ReplaceAll {
                    query,
                    replacement,
                    match_case,
                } => {
                    self.perform_replace_all(&query, &replacement, match_case);
                }
                DialogEvent::GoToLine(line) => {
                    self.go_to_line(line);
                }
                DialogEvent::ApplyFont {
                    family_id,
                    style,
                    size_pt,
                } => {
                    self.editor_font_family_id = family_id;
                    self.editor_font_style = style;
                    self.editor_font_size_pt = size_pt;
                    self.request_editor_focus = true;
                }
                DialogEvent::ApplyPageSetup(cfg) => {
                    self.page_setup = cfg;
                    self.request_editor_focus = true;
                }
            }
        }
    }
}

impl eframe::App for NotepadApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Interceptar el cierre nativo de la ventana (botón X o Alt+F4)
        if ctx.input(|i| i.viewport().close_requested()) && self.is_modified && !self.allow_close {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.pending_action = Some(PendingAction::Exit);
            self.show_save_confirm = true;
        }

        // Mantener referencia al icono vivo en caso de recarga de textura
        if self.icon_texture.is_none() {
            self.icon_texture = Some(ctx.load_texture(
                "notepad_win10_icon",
                self.raw_icon.to_color_image(),
                TextureOptions::NEAREST,
            ));
        }

        self.sync_window_title(ctx);
        self.handle_drag_and_drop(ctx);
        self.handle_shortcuts(ctx);

        self.render_menu_bar(ctx);
        self.render_status_bar(ctx);
        self.render_editor(ctx);

        // Cuadros de diálogo clásicos de Windows 10
        let mut events = Vec::new();
        show_find_replace_dialog(ctx, &mut self.find_replace, &mut events);
        show_goto_dialog(ctx, &mut self.goto_state, &mut events, &mut self.alert);
        show_font_dialog(ctx, &mut self.font_dialog, &self.font_catalog, &mut events);
        show_page_setup_dialog(ctx, &mut self.page_setup_dialog, &mut events);
        show_about_dialog(ctx, &mut self.show_about, self.icon_texture.as_ref());

        if self.show_save_confirm {
            let doc_name = self.document_name();
            show_save_confirm_dialog(ctx, &doc_name, &mut events);
        }

        show_alert_dialog(ctx, &mut self.alert);
        self.process_dialog_events(events, ctx);
    }
}

fn status_panel_cell(ui: &mut Ui, text: &str, width: f32, clickable: bool) -> egui::Response {
    let sense = if clickable {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 21.0), sense);

    if ui.is_rect_visible(rect) {
        if clickable && response.hovered() {
            ui.painter().rect_filled(
                rect.shrink2(Vec2::new(1.0, 1.0)),
                Rounding::ZERO,
                Color32::from_rgb(229, 241, 251),
            );
        }

        // Separador vertical clásico a la izquierda del panel
        ui.painter().line_segment(
            [
                Pos2::new(rect.left(), rect.top() + 3.0),
                Pos2::new(rect.left(), rect.bottom() - 3.0),
            ],
            Stroke::new(1.0_f32, WIN10_SEPARATOR),
        );

        ui.painter().text(
            Pos2::new(rect.left() + 8.0, rect.center().y),
            Align2::LEFT_CENTER,
            text,
            ui_font(),
            WIN10_BLACK,
        );
    }

    response
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for &b in input.as_bytes() {
        let unreserved = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~');
        if unreserved {
            out.push(char::from(b));
        } else if b == b' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::percent_encode;

    #[test]
    fn percent_encodes_utf8_query() {
        assert_eq!(percent_encode("hola mundo"), "hola+mundo");
        assert_eq!(percent_encode("café & rust"), "caf%C3%A9+%26+rust");
    }
}
