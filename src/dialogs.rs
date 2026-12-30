//! Cuadros de diálogo fieles al Bloc de notas de Windows 10:
//! - Confirmación de guardado ("Guardar", "No guardar", "Cancelar")
//! - Buscar y Reemplazar (flotantes / modeless)
//! - Ir a la línea (modal)
//! - Fuente con lista de fuentes del sistema y vista previa `AaBbYyZz`
//! - Configurar página con vista previa en vivo
//! - Acerca del Bloc de notas (estilo `winver` de Windows 10)
//! - Mensajes informativos y de error

use eframe::egui::{
    self, Align2, Color32, FontId, Frame, Margin, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2,
};

use crate::fonts::{FontCatalog, FontStyleChoice, CLASSIC_FONT_SIZES};
use crate::theme::{
    ui_font, win10_button, win10_text_input, WIN10_ACCENT, WIN10_BLACK, WIN10_DIALOG_BG,
    WIN10_INPUT_BORDER, WIN10_SEPARATOR, WIN10_WHITE,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveConfirmOutcome {
    Save,
    DontSave,
    Cancel,
}

#[derive(Debug, Clone)]
pub enum DialogEvent {
    SaveConfirm(SaveConfirmOutcome),
    FindNext {
        query: String,
        match_case: bool,
        wrap_around: bool,
        search_down: bool,
    },
    ReplaceOne {
        query: String,
        replacement: String,
        match_case: bool,
        wrap_around: bool,
    },
    ReplaceAll {
        query: String,
        replacement: String,
        match_case: bool,
    },
    GoToLine(usize),
    ApplyFont {
        family_id: String,
        style: FontStyleChoice,
        size_pt: u16,
    },
    ApplyPageSetup(PageSetupConfig),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaperSize {
    Letter,
    A4,
    Legal,
    Executive,
}

impl PaperSize {
    pub const ALL: [Self; 4] = [Self::Letter, Self::A4, Self::Legal, Self::Executive];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Letter => "Carta",
            Self::A4 => "A4",
            Self::Legal => "Oficio (Legal)",
            Self::Executive => "Ejecutivo",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageOrientation {
    Portrait,
    Landscape,
}

#[derive(Debug, Clone)]
pub struct PageSetupConfig {
    pub paper_size: PaperSize,
    pub orientation: PageOrientation,
    pub margin_left_mm: String,
    pub margin_right_mm: String,
    pub margin_top_mm: String,
    pub margin_bottom_mm: String,
    pub header: String,
    pub footer: String,
}

impl Default for PageSetupConfig {
    fn default() -> Self {
        Self {
            paper_size: PaperSize::Letter,
            orientation: PageOrientation::Portrait,
            margin_left_mm: "20".to_owned(),
            margin_right_mm: "20".to_owned(),
            margin_top_mm: "25".to_owned(),
            margin_bottom_mm: "25".to_owned(),
            header: "&f".to_owned(),
            footer: "Página &p".to_owned(),
        }
    }
}

#[derive(Default)]
pub struct FindReplaceState {
    pub open: bool,
    pub replace_mode: bool,
    pub query: String,
    pub replacement: String,
    pub match_case: bool,
    pub wrap_around: bool,
    pub search_down: bool,
    pub request_focus: bool,
}

impl FindReplaceState {
    pub fn new() -> Self {
        Self {
            open: false,
            replace_mode: false,
            query: String::new(),
            replacement: String::new(),
            match_case: false,
            wrap_around: true,
            search_down: true,
            request_focus: false,
        }
    }
}

pub struct GoToState {
    pub open: bool,
    pub input: String,
    pub max_lines: usize,
    pub request_focus: bool,
}

impl Default for GoToState {
    fn default() -> Self {
        Self {
            open: false,
            input: "1".to_owned(),
            max_lines: 1,
            request_focus: false,
        }
    }
}

pub struct FontDialogState {
    pub open: bool,
    pub selected_family_id: String,
    pub selected_style: FontStyleChoice,
    pub selected_size_pt: u16,
    pub size_input: String,
}

impl Default for FontDialogState {
    fn default() -> Self {
        Self {
            open: false,
            selected_family_id: "consolas".to_owned(),
            selected_style: FontStyleChoice::Normal,
            selected_size_pt: 11,
            size_input: "11".to_owned(),
        }
    }
}

#[derive(Default)]
pub struct PageSetupDialogState {
    pub open: bool,
    pub draft: PageSetupConfig,
}

#[derive(Debug, Clone)]
pub struct AlertDialogState {
    pub title: String,
    pub message: String,
    pub is_error: bool,
}

fn draw_modal_backdrop(ctx: &egui::Context, id_salt: &str) {
    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new(id_salt))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter()
                .rect_filled(rect, Rounding::ZERO, Color32::from_black_alpha(28));
        });
}

/// 1. Cuadro de confirmación de guardado de Windows 10.
pub fn show_save_confirm_dialog(
    ctx: &egui::Context,
    doc_name: &str,
    events: &mut Vec<DialogEvent>,
) {
    draw_modal_backdrop(ctx, "modal_backdrop_save_confirm");

    egui::Window::new("Bloc de notas")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(370.0, 128.0))
        .frame(
            Frame::window(&ctx.style())
                .fill(WIN10_WHITE)
                .inner_margin(Margin::ZERO),
        )
        .show(ctx, |ui| {
            // Cuerpo blanco clásico de TaskDialog de Windows 10
            Frame::none()
                .fill(WIN10_WHITE)
                .inner_margin(Margin::symmetric(16.0, 18.0))
                .show(ui, |ui| {
                    ui.set_min_width(338.0);
                    ui.label(
                        egui::RichText::new(format!("¿Desea guardar los cambios en {doc_name}?"))
                            .font(FontId::proportional(14.0))
                            .color(Color32::from_rgb(0, 51, 153)),
                    );
                });

            // Línea divisoria + barra inferior gris #F0F0F0
            let sep_rect = ui
                .allocate_exact_size(Vec2::new(370.0, 1.0), Sense::hover())
                .0;
            ui.painter()
                .rect_filled(sep_rect, Rounding::ZERO, WIN10_SEPARATOR);

            Frame::none()
                .fill(WIN10_DIALOG_BG)
                .inner_margin(Margin::symmetric(12.0, 10.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(68.0);
                        if win10_button(ui, "Guardar", 84.0, true, true).clicked() {
                            events.push(DialogEvent::SaveConfirm(SaveConfirmOutcome::Save));
                        }
                        if win10_button(ui, "No guardar", 92.0, true, false).clicked() {
                            events.push(DialogEvent::SaveConfirm(SaveConfirmOutcome::DontSave));
                        }
                        if win10_button(ui, "Cancelar", 84.0, true, false).clicked() {
                            events.push(DialogEvent::SaveConfirm(SaveConfirmOutcome::Cancel));
                        }
                    });
                });
        });

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        events.push(DialogEvent::SaveConfirm(SaveConfirmOutcome::Cancel));
    }
}

/// 2. Diálogo flotante (modeless) Buscar / Reemplazar de Windows 10.
pub fn show_find_replace_dialog(
    ctx: &egui::Context,
    state: &mut FindReplaceState,
    events: &mut Vec<DialogEvent>,
) {
    if !state.open {
        return;
    }

    let title = if state.replace_mode {
        "Reemplazar"
    } else {
        "Buscar"
    };

    let mut keep_open = state.open;
    let mut close_clicked = false;
    let width = 415.0;

    egui::Window::new(title)
        .id(egui::Id::new("win10_find_replace_window"))
        .open(&mut keep_open)
        .collapsible(false)
        .resizable(false)
        .default_pos(Pos2::new(210.0, 110.0))
        .default_width(width)
        .max_width(width)
        .frame(
            Frame::window(&ctx.style())
                .fill(WIN10_DIALOG_BG)
                .inner_margin(Margin::same(10.0)),
        )
        .show(ctx, |ui| {
            let has_query = !state.query.is_empty();
            let mut enter_pressed = false;

            ui.horizontal_top(|ui| {
                // Columna izquierda: campos y opciones
                ui.vertical(|ui| {
                    ui.set_width(288.0);

                    ui.horizontal(|ui| {
                        ui.add_sized(
                            Vec2::new(92.0, 20.0),
                            egui::Label::new(egui::RichText::new("Buscar:").font(ui_font())),
                        );
                        let resp = win10_text_input(ui, &mut state.query, 184.0);
                        if state.request_focus {
                            resp.request_focus();
                            state.request_focus = false;
                        }
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            enter_pressed = true;
                        }
                    });

                    if state.replace_mode {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.add_sized(
                                Vec2::new(92.0, 20.0),
                                egui::Label::new(
                                    egui::RichText::new("Reemplazar por:").font(ui_font()),
                                ),
                            );
                            let resp = win10_text_input(ui, &mut state.replacement, 184.0);
                            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                enter_pressed = true;
                            }
                        });
                    }

                    ui.add_space(10.0);

                    if state.replace_mode {
                        ui.checkbox(&mut state.match_case, "Coincidir mayúsculas y minúsculas");
                        ui.checkbox(&mut state.wrap_around, "Ajustar alrededor");
                    } else {
                        ui.horizontal_top(|ui| {
                            ui.vertical(|ui| {
                                ui.add_space(6.0);
                                ui.checkbox(&mut state.match_case, "Coincidir mayús./minús.");
                                ui.checkbox(&mut state.wrap_around, "Ajustar alrededor");
                            });

                            ui.add_space(6.0);

                            // GroupBox clásico "Dirección"
                            Frame::none()
                                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(200, 200, 200)))
                                .inner_margin(Margin::symmetric(8.0, 5.0))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new("Dirección")
                                                .font(FontId::proportional(11.0)),
                                        );
                                        ui.horizontal(|ui| {
                                            ui.radio_value(&mut state.search_down, false, "Arriba");
                                            ui.radio_value(&mut state.search_down, true, "Abajo");
                                        });
                                    });
                                });
                        });
                    }
                });

                ui.add_space(6.0);

                // Columna derecha: botones de acción estilo Windows 10
                ui.vertical(|ui| {
                    if win10_button(ui, "Buscar siguiente", 108.0, has_query, true).clicked()
                        || (enter_pressed && has_query)
                    {
                        events.push(DialogEvent::FindNext {
                            query: state.query.clone(),
                            match_case: state.match_case,
                            wrap_around: state.wrap_around,
                            search_down: if state.replace_mode {
                                true
                            } else {
                                state.search_down
                            },
                        });
                    }

                    if state.replace_mode {
                        ui.add_space(4.0);
                        if win10_button(ui, "Reemplazar", 108.0, has_query, false).clicked() {
                            events.push(DialogEvent::ReplaceOne {
                                query: state.query.clone(),
                                replacement: state.replacement.clone(),
                                match_case: state.match_case,
                                wrap_around: state.wrap_around,
                            });
                        }

                        ui.add_space(4.0);
                        if win10_button(ui, "Reemplazar todo", 108.0, has_query, false).clicked() {
                            events.push(DialogEvent::ReplaceAll {
                                query: state.query.clone(),
                                replacement: state.replacement.clone(),
                                match_case: state.match_case,
                            });
                        }
                    }

                    ui.add_space(4.0);
                    if win10_button(ui, "Cancelar", 108.0, true, false).clicked() {
                        close_clicked = true;
                    }
                });
            });
        });

    if close_clicked || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        keep_open = false;
    }

    state.open = keep_open;
}

/// 3. Cuadro de diálogo modal "Ir a la línea".
pub fn show_goto_dialog(
    ctx: &egui::Context,
    state: &mut GoToState,
    events: &mut Vec<DialogEvent>,
    alert: &mut Option<AlertDialogState>,
) {
    if !state.open {
        return;
    }

    draw_modal_backdrop(ctx, "modal_backdrop_goto");

    let mut keep_open = state.open;
    let mut close_clicked = false;

    egui::Window::new("Ir a la línea")
        .id(egui::Id::new("win10_goto_window"))
        .open(&mut keep_open)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .default_width(275.0)
        .max_width(275.0)
        .frame(
            Frame::window(&ctx.style())
                .fill(WIN10_DIALOG_BG)
                .inner_margin(Margin::same(12.0)),
        )
        .show(ctx, |ui| {
            ui.label("Número de línea:");
            ui.add_space(4.0);

            let resp = win10_text_input(ui, &mut state.input, 243.0);
            if state.request_focus {
                resp.request_focus();
                state.request_focus = false;
            }

            // Mantener solo dígitos como en el Bloc de notas de Windows 10
            state.input.retain(|c| c.is_ascii_digit());

            let parsed = state.input.trim().parse::<usize>().ok();
            let valid_non_zero = parsed.map(|n| n > 0).unwrap_or(false);
            let submit = (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                && valid_non_zero;

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.add_space(84.0);
                if win10_button(ui, "Ir a", 78.0, valid_non_zero, true).clicked() || submit {
                    if let Some(num) = parsed {
                        if num == 0 || num > state.max_lines {
                            *alert = Some(AlertDialogState {
                                title: "Bloc de notas - Ir a la línea".to_owned(),
                                message:
                                    "El número de línea es mayor que el número total de líneas."
                                        .to_owned(),
                                is_error: false,
                            });
                            state.input = state.max_lines.to_string();
                        } else {
                            events.push(DialogEvent::GoToLine(num));
                            close_clicked = true;
                        }
                    }
                }
                if win10_button(ui, "Cancelar", 78.0, true, false).clicked() {
                    close_clicked = true;
                }
            });
        });

    if close_clicked || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        keep_open = false;
    }

    state.open = keep_open;
}

/// 4. Cuadro de diálogo modal "Fuente" idéntico a ChooseFont de Windows 10.
pub fn show_font_dialog(
    ctx: &egui::Context,
    state: &mut FontDialogState,
    catalog: &FontCatalog,
    events: &mut Vec<DialogEvent>,
) {
    if !state.open {
        return;
    }

    draw_modal_backdrop(ctx, "modal_backdrop_font");
    let mut keep_open = state.open;
    let mut close_clicked = false;

    egui::Window::new("Fuente")
        .id(egui::Id::new("win10_font_window"))
        .open(&mut keep_open)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .default_width(440.0)
        .max_width(440.0)
        .frame(
            Frame::window(&ctx.style())
                .fill(WIN10_DIALOG_BG)
                .inner_margin(Margin::same(12.0)),
        )
        .show(ctx, |ui| {
            ui.horizontal_top(|ui| {
                // Columna 1: Fuente
                ui.vertical(|ui| {
                    ui.set_width(185.0);
                    ui.label("Fuente:");
                    let mut current_name =
                        catalog.display_name(&state.selected_family_id).to_owned();
                    let _ = win10_text_input(ui, &mut current_name, 175.0);

                    Frame::none()
                        .fill(WIN10_WHITE)
                        .stroke(Stroke::new(1.0_f32, WIN10_INPUT_BORDER))
                        .inner_margin(Margin::same(2.0))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("font_list_scroll")
                                .max_height(130.0)
                                .min_scrolled_height(130.0)
                                .show(ui, |ui| {
                                    ui.set_min_width(175.0);
                                    for entry in &catalog.entries {
                                        let selected = entry.family_id == state.selected_family_id;
                                        let fam = catalog
                                            .egui_family(&entry.family_id, FontStyleChoice::Normal);
                                        if selectable_list_row(
                                            ui,
                                            &entry.display_name,
                                            FontId::new(12.5, fam),
                                            selected,
                                        ) {
                                            state.selected_family_id = entry.family_id.clone();
                                        }
                                    }
                                });
                        });
                });

                ui.add_space(8.0);

                // Columna 2: Estilo de fuente
                ui.vertical(|ui| {
                    ui.set_width(142.0);
                    ui.label("Estilo de fuente:");
                    let mut style_name = state.selected_style.display_name().to_owned();
                    let _ = win10_text_input(ui, &mut style_name, 132.0);

                    Frame::none()
                        .fill(WIN10_WHITE)
                        .stroke(Stroke::new(1.0_f32, WIN10_INPUT_BORDER))
                        .inner_margin(Margin::same(2.0))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("style_list_scroll")
                                .max_height(130.0)
                                .min_scrolled_height(130.0)
                                .show(ui, |ui| {
                                    ui.set_min_width(132.0);
                                    for style in FontStyleChoice::ALL {
                                        let selected = style == state.selected_style;
                                        let fam =
                                            catalog.egui_family(&state.selected_family_id, style);
                                        if selectable_list_row(
                                            ui,
                                            style.display_name(),
                                            FontId::new(12.0, fam),
                                            selected,
                                        ) {
                                            state.selected_style = style;
                                        }
                                    }
                                });
                        });
                });

                ui.add_space(8.0);

                // Columna 3: Tamaño
                ui.vertical(|ui| {
                    ui.set_width(72.0);
                    ui.label("Tamaño:");
                    let size_resp = win10_text_input(ui, &mut state.size_input, 62.0);
                    if size_resp.changed() {
                        state.size_input.retain(|c| c.is_ascii_digit());
                        if let Ok(val) = state.size_input.parse::<u16>() {
                            if (6..=120).contains(&val) {
                                state.selected_size_pt = val;
                            }
                        }
                    }

                    Frame::none()
                        .fill(WIN10_WHITE)
                        .stroke(Stroke::new(1.0_f32, WIN10_INPUT_BORDER))
                        .inner_margin(Margin::same(2.0))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("size_list_scroll")
                                .max_height(130.0)
                                .min_scrolled_height(130.0)
                                .show(ui, |ui| {
                                    ui.set_min_width(62.0);
                                    for &sz in CLASSIC_FONT_SIZES {
                                        let selected = sz == state.selected_size_pt;
                                        if selectable_list_row(
                                            ui,
                                            &sz.to_string(),
                                            ui_font(),
                                            selected,
                                        ) {
                                            state.selected_size_pt = sz;
                                            state.size_input = sz.to_string();
                                        }
                                    }
                                });
                        });
                });
            });

            ui.add_space(12.0);

            // Marco de vista previa "Muestra" clásico de Windows 10
            ui.horizontal(|ui| {
                ui.add_space(194.0);
                Frame::none()
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(190, 190, 190)))
                    .inner_margin(Margin::symmetric(10.0, 6.0))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(204.0);
                            ui.label(
                                egui::RichText::new("Muestra").font(FontId::proportional(11.0)),
                            );
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::new(204.0, 56.0), Sense::hover());
                            ui.painter()
                                .rect_filled(rect, Rounding::ZERO, WIN10_DIALOG_BG);
                            let preview_fam = catalog
                                .egui_family(&state.selected_family_id, state.selected_style);
                            let preview_px =
                                (f32::from(state.selected_size_pt) * 1.333).clamp(10.0, 44.0);
                            ui.painter().with_clip_rect(rect).text(
                                rect.center(),
                                Align2::CENTER_CENTER,
                                "AaBbYyZz",
                                FontId::new(preview_px, preview_fam),
                                WIN10_BLACK,
                            );
                        });
                    });
            });

            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.add_space(250.0);
                if win10_button(ui, "Aceptar", 80.0, true, true).clicked() {
                    events.push(DialogEvent::ApplyFont {
                        family_id: state.selected_family_id.clone(),
                        style: state.selected_style,
                        size_pt: state.selected_size_pt.clamp(6, 120),
                    });
                    close_clicked = true;
                }
                if win10_button(ui, "Cancelar", 80.0, true, false).clicked() {
                    close_clicked = true;
                }
            });
        });

    if close_clicked || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        keep_open = false;
    }

    state.open = keep_open;
}

fn selectable_list_row(ui: &mut Ui, label: &str, font: FontId, selected: bool) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 19.0), Sense::click());
    if ui.is_rect_visible(rect) {
        if selected {
            ui.painter().rect_filled(rect, Rounding::ZERO, WIN10_ACCENT);
        } else if response.hovered() {
            ui.painter()
                .rect_filled(rect, Rounding::ZERO, Color32::from_rgb(229, 243, 255));
        }
        let color = if selected { WIN10_WHITE } else { WIN10_BLACK };
        ui.painter().text(
            Pos2::new(rect.left() + 4.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            font,
            color,
        );
    }
    response.clicked()
}

/// 5. Cuadro de diálogo modal "Configurar página" estilo Windows 10 Notepad.
pub fn show_page_setup_dialog(
    ctx: &egui::Context,
    state: &mut PageSetupDialogState,
    events: &mut Vec<DialogEvent>,
) {
    if !state.open {
        return;
    }

    draw_modal_backdrop(ctx, "modal_backdrop_page_setup");
    let mut keep_open = state.open;
    let mut close_clicked = false;

    egui::Window::new("Configurar página")
        .id(egui::Id::new("win10_page_setup_window"))
        .open(&mut keep_open)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .default_width(470.0)
        .max_width(470.0)
        .frame(
            Frame::window(&ctx.style())
                .fill(WIN10_DIALOG_BG)
                .inner_margin(Margin::same(12.0)),
        )
        .show(ctx, |ui| {
            ui.horizontal_top(|ui| {
                // Izquierda: Papel, Orientación, Márgenes, Encabezado/Pie
                ui.vertical(|ui| {
                    ui.set_width(310.0);

                    // Grupo Papel
                    Frame::none()
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(195, 195, 195)))
                        .inner_margin(Margin::same(8.0))
                        .show(ui, |ui| {
                            ui.set_width(292.0);
                            ui.label(egui::RichText::new("Papel").font(FontId::proportional(11.0)));
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label("Tamaño:");
                                egui::ComboBox::from_id_salt("page_setup_paper_size")
                                    .width(205.0)
                                    .selected_text(state.draft.paper_size.display_name())
                                    .show_ui(ui, |ui| {
                                        for ps in PaperSize::ALL {
                                            ui.selectable_value(
                                                &mut state.draft.paper_size,
                                                ps,
                                                ps.display_name(),
                                            );
                                        }
                                    });
                            });
                        });

                    ui.add_space(8.0);

                    ui.horizontal_top(|ui| {
                        // Grupo Orientación
                        Frame::none()
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(195, 195, 195)))
                            .inner_margin(Margin::same(8.0))
                            .show(ui, |ui| {
                                ui.set_width(96.0);
                                ui.label(
                                    egui::RichText::new("Orientación")
                                        .font(FontId::proportional(11.0)),
                                );
                                ui.add_space(4.0);
                                ui.radio_value(
                                    &mut state.draft.orientation,
                                    PageOrientation::Portrait,
                                    "Vertical",
                                );
                                ui.radio_value(
                                    &mut state.draft.orientation,
                                    PageOrientation::Landscape,
                                    "Horizontal",
                                );
                            });

                        ui.add_space(6.0);

                        // Grupo Márgenes (mm)
                        Frame::none()
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(195, 195, 195)))
                            .inner_margin(Margin::same(8.0))
                            .show(ui, |ui| {
                                ui.set_width(174.0);
                                ui.label(
                                    egui::RichText::new("Márgenes (milímetros)")
                                        .font(FontId::proportional(11.0)),
                                );
                                ui.add_space(4.0);
                                egui::Grid::new("page_setup_margins_grid")
                                    .spacing(Vec2::new(6.0, 4.0))
                                    .show(ui, |ui| {
                                        ui.label("Izq.:");
                                        win10_text_input(ui, &mut state.draft.margin_left_mm, 34.0);
                                        ui.label("Der.:");
                                        win10_text_input(
                                            ui,
                                            &mut state.draft.margin_right_mm,
                                            34.0,
                                        );
                                        ui.end_row();

                                        ui.label("Sup.:");
                                        win10_text_input(ui, &mut state.draft.margin_top_mm, 34.0);
                                        ui.label("Inf.:");
                                        win10_text_input(
                                            ui,
                                            &mut state.draft.margin_bottom_mm,
                                            34.0,
                                        );
                                        ui.end_row();
                                    });
                            });
                    });

                    ui.add_space(10.0);

                    egui::Grid::new("page_setup_hf_grid")
                        .spacing(Vec2::new(8.0, 6.0))
                        .show(ui, |ui| {
                            ui.label("Encabezado:");
                            win10_text_input(ui, &mut state.draft.header, 210.0);
                            ui.end_row();

                            ui.label("Pie de página:");
                            win10_text_input(ui, &mut state.draft.footer, 210.0);
                            ui.end_row();
                        });
                });

                ui.add_space(10.0);

                // Derecha: Vista previa en vivo
                Frame::none()
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(195, 195, 195)))
                    .inner_margin(Margin::same(8.0))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(120.0);
                            ui.label(
                                egui::RichText::new("Vista previa")
                                    .font(FontId::proportional(11.0)),
                            );
                            let (area, _) =
                                ui.allocate_exact_size(Vec2::new(120.0, 175.0), Sense::hover());

                            let (pw, ph) = match state.draft.orientation {
                                PageOrientation::Portrait => (88.0, 118.0),
                                PageOrientation::Landscape => (110.0, 82.0),
                            };
                            let page = Rect::from_center_size(area.center(), Vec2::new(pw, ph));
                            let shadow = page.translate(Vec2::new(3.0, 3.0));
                            ui.painter().rect_filled(
                                shadow,
                                Rounding::ZERO,
                                Color32::from_rgb(145, 145, 145),
                            );
                            ui.painter().rect(
                                page,
                                Rounding::ZERO,
                                WIN10_WHITE,
                                Stroke::new(1.0_f32, WIN10_BLACK),
                            );

                            // Líneas de texto simuladas dentro de márgenes
                            let inner = page.shrink(12.0);
                            for row in 0..8 {
                                let y = inner.top() + (row as f32) * 8.0;
                                if y + 2.0 < inner.bottom() {
                                    let len = if row % 3 == 2 {
                                        inner.width() * 0.65
                                    } else {
                                        inner.width()
                                    };
                                    ui.painter().line_segment(
                                        [
                                            Pos2::new(inner.left(), y),
                                            Pos2::new(inner.left() + len, y),
                                        ],
                                        Stroke::new(1.5_f32, Color32::from_rgb(175, 175, 175)),
                                    );
                                }
                            }
                        });
                    });
            });

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.add_space(288.0);
                if win10_button(ui, "Aceptar", 80.0, true, true).clicked() {
                    events.push(DialogEvent::ApplyPageSetup(state.draft.clone()));
                    close_clicked = true;
                }
                if win10_button(ui, "Cancelar", 80.0, true, false).clicked() {
                    close_clicked = true;
                }
            });
        });

    if close_clicked || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        keep_open = false;
    }

    state.open = keep_open;
}

/// 6. Diálogo modal "Acerca del Bloc de notas" con diseño limpio y profesional.
pub fn show_about_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    app_icon: Option<&egui::TextureHandle>,
) {
    if !*open {
        return;
    }

    draw_modal_backdrop(ctx, "modal_backdrop_about");
    let mut keep_open = *open;
    let mut close_clicked = false;

    egui::Window::new("Acerca del Bloc de notas")
        .id(egui::Id::new("win10_about_window"))
        .open(&mut keep_open)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .default_width(440.0)
        .max_width(440.0)
        .frame(
            Frame::window(&ctx.style())
                .fill(WIN10_WHITE)
                .inner_margin(Margin::ZERO),
        )
        .show(ctx, |ui| {
            // Cabecera limpia con el icono de la aplicación, título y versión
            Frame::none()
                .fill(WIN10_WHITE)
                .inner_margin(Margin {
                    left: 22.0,
                    right: 22.0,
                    top: 18.0,
                    bottom: 14.0,
                })
                .show(ui, |ui| {
                    ui.set_min_width(396.0);
                    ui.horizontal(|ui| {
                        if let Some(tex) = app_icon {
                            ui.image((tex.id(), Vec2::splat(42.0)));
                            ui.add_space(14.0);
                        }
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new("Retro Notepad")
                                    .font(FontId::proportional(20.0))
                                    .color(Color32::from_rgb(24, 24, 24)),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                egui::RichText::new("Versión 1.0.0  •  Desarrollado en Rust")
                                    .font(FontId::proportional(11.5))
                                    .color(Color32::from_rgb(96, 96, 96)),
                            );
                        });
                    });
                });

            // Separador sutil
            let (sep, _) = ui.allocate_exact_size(Vec2::new(440.0, 2.0), Sense::hover());
            ui.painter().rect_filled(
                sep.shrink2(Vec2::new(22.0, 0.5)),
                Rounding::ZERO,
                WIN10_SEPARATOR,
            );

            // Descripción profesional y concisa
            Frame::none()
                .fill(WIN10_WHITE)
                .inner_margin(Margin {
                    left: 22.0,
                    right: 22.0,
                    top: 14.0,
                    bottom: 18.0,
                })
                .show(ui, |ui| {
                    ui.set_width(396.0);
                    ui.label(
                        egui::RichText::new(
                            "Editor de texto ligero y rápido basado en el estilo clásico del Bloc de notas de Windows 10.",
                        )
                        .font(FontId::proportional(12.5))
                        .color(WIN10_BLACK),
                    );
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new(
                            "Compatible con codificaciones UTF-8, UTF-8 con BOM, UTF-16 LE/BE y ANSI, preservación de saltos de línea (CRLF, LF y CR), búsqueda y reemplazo, fuentes del sistema, zoom dinámico y registro automático .LOG.",
                        )
                        .font(ui_font())
                        .color(Color32::from_rgb(72, 72, 72)),
                    );
                });

            // Barra inferior gris con botón Aceptar
            let (sep2, _) = ui.allocate_exact_size(Vec2::new(440.0, 1.0), Sense::hover());
            ui.painter()
                .rect_filled(sep2, Rounding::ZERO, WIN10_SEPARATOR);

            Frame::none()
                .fill(WIN10_DIALOG_BG)
                .inner_margin(Margin::symmetric(14.0, 10.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(330.0);
                        if win10_button(ui, "Aceptar", 80.0, true, true).clicked() {
                            close_clicked = true;
                        }
                    });
                });
        });

    if close_clicked
        || ctx.input(|i| i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::Enter))
    {
        keep_open = false;
    }

    *open = keep_open;
}

/// 7. Cuadro de mensaje informativo / error clásico de Windows 10.
pub fn show_alert_dialog(ctx: &egui::Context, alert: &mut Option<AlertDialogState>) {
    let Some(info) = alert.clone() else {
        return;
    };

    draw_modal_backdrop(ctx, "modal_backdrop_alert");
    let mut close = false;

    egui::Window::new(&info.title)
        .id(egui::Id::new("win10_alert_window"))
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .default_width(340.0)
        .max_width(340.0)
        .frame(
            Frame::window(&ctx.style())
                .fill(WIN10_WHITE)
                .inner_margin(Margin::ZERO),
        )
        .show(ctx, |ui| {
            Frame::none()
                .fill(WIN10_WHITE)
                .inner_margin(Margin::symmetric(16.0, 16.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (icon_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                        let badge_color = if info.is_error {
                            Color32::from_rgb(209, 52, 56)
                        } else {
                            WIN10_ACCENT
                        };
                        ui.painter()
                            .circle_filled(icon_rect.center(), 13.0, badge_color);
                        ui.painter().text(
                            icon_rect.center(),
                            Align2::CENTER_CENTER,
                            if info.is_error { "✕" } else { "i" },
                            FontId::proportional(15.0),
                            WIN10_WHITE,
                        );
                        ui.add_space(10.0);
                        ui.label(egui::RichText::new(&info.message).font(ui_font()));
                    });
                });

            let (sep, _) = ui.allocate_exact_size(Vec2::new(340.0, 1.0), Sense::hover());
            ui.painter()
                .rect_filled(sep, Rounding::ZERO, WIN10_SEPARATOR);

            Frame::none()
                .fill(WIN10_DIALOG_BG)
                .inner_margin(Margin::symmetric(12.0, 8.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(236.0);
                        if win10_button(ui, "Aceptar", 80.0, true, true).clicked() {
                            close = true;
                        }
                    });
                });
        });

    if ctx.input(|i| i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::Enter)) {
        close = true;
    }

    if close {
        *alert = None;
    }
}
