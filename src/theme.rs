//! Paleta de colores, métricas y controles fieles al Bloc de notas de Windows 10.

use eframe::egui::{
    self, Color32, FontId, Margin, Rect, Response, Rounding, Sense, Stroke, Style, Ui, Vec2,
    Visuals,
};

pub const WIN10_WHITE: Color32 = Color32::from_rgb(255, 255, 255);
pub const WIN10_BLACK: Color32 = Color32::from_rgb(0, 0, 0);
pub const WIN10_DIALOG_BG: Color32 = Color32::from_rgb(240, 240, 240);
pub const WIN10_MENU_BG: Color32 = Color32::from_rgb(242, 242, 242);
pub const WIN10_MENU_BORDER: Color32 = Color32::from_rgb(204, 204, 204);
pub const WIN10_MENU_HOVER: Color32 = Color32::from_rgb(145, 201, 247);
pub const WIN10_MENUBAR_HOVER_BG: Color32 = Color32::from_rgb(229, 243, 255);
pub const WIN10_MENUBAR_HOVER_BORDER: Color32 = Color32::from_rgb(204, 232, 255);
pub const WIN10_SEPARATOR: Color32 = Color32::from_rgb(215, 215, 215);
pub const WIN10_STATUS_BG: Color32 = Color32::from_rgb(240, 240, 240);
pub const WIN10_ACCENT: Color32 = Color32::from_rgb(0, 120, 215);
pub const WIN10_ACCENT_DARK: Color32 = Color32::from_rgb(0, 84, 153);
pub const WIN10_BTN_BG: Color32 = Color32::from_rgb(225, 225, 225);
pub const WIN10_BTN_BORDER: Color32 = Color32::from_rgb(173, 173, 173);
pub const WIN10_BTN_HOVER_BG: Color32 = Color32::from_rgb(229, 241, 251);
pub const WIN10_BTN_ACTIVE_BG: Color32 = Color32::from_rgb(204, 228, 247);
pub const WIN10_DISABLED_TEXT: Color32 = Color32::from_rgb(131, 131, 131);
pub const WIN10_INPUT_BORDER: Color32 = Color32::from_rgb(122, 122, 122);
pub const WIN10_SCROLL_TRACK: Color32 = Color32::from_rgb(240, 240, 240);
pub const WIN10_SCROLL_THUMB: Color32 = Color32::from_rgb(205, 205, 205);
pub const WIN10_SCROLL_HOVER: Color32 = Color32::from_rgb(166, 166, 166);
pub const WIN10_SCROLL_ACTIVE: Color32 = Color32::from_rgb(96, 96, 96);

pub fn ui_font() -> FontId {
    FontId::proportional(12.0)
}

pub fn apply_windows10_style(ctx: &egui::Context) {
    let mut style = Style::default();
    let mut visuals = Visuals::light();

    visuals.override_text_color = Some(WIN10_BLACK);
    visuals.window_fill = WIN10_DIALOG_BG;
    visuals.panel_fill = WIN10_WHITE;
    visuals.extreme_bg_color = WIN10_WHITE;
    visuals.faint_bg_color = WIN10_DIALOG_BG;
    visuals.window_rounding = Rounding::ZERO;
    visuals.menu_rounding = Rounding::ZERO;
    visuals.window_stroke = Stroke::new(1.0_f32, Color32::from_rgb(160, 160, 160));
    visuals.window_shadow = egui::epaint::Shadow {
        offset: Vec2::new(2.0, 2.0),
        blur: 6.0,
        spread: 0.0,
        color: Color32::from_black_alpha(45),
    };
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: Vec2::new(2.0, 2.0),
        blur: 4.0,
        spread: 0.0,
        color: Color32::from_black_alpha(40),
    };

    visuals.selection.bg_fill = WIN10_ACCENT;
    visuals.selection.stroke = Stroke::new(1.0_f32, WIN10_WHITE);

    // Widgets estilo Win32 clásico de Windows 10 (esquinas rectas)
    visuals.widgets.noninteractive.rounding = Rounding::ZERO;
    visuals.widgets.noninteractive.bg_fill = WIN10_DIALOG_BG;
    visuals.widgets.noninteractive.weak_bg_fill = WIN10_DIALOG_BG;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, WIN10_SEPARATOR);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, WIN10_BLACK);

    visuals.widgets.inactive.rounding = Rounding::ZERO;
    visuals.widgets.inactive.bg_fill = WIN10_BTN_BG;
    visuals.widgets.inactive.weak_bg_fill = WIN10_BTN_BG;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, WIN10_BTN_BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, WIN10_BLACK);

    visuals.widgets.hovered.rounding = Rounding::ZERO;
    visuals.widgets.hovered.bg_fill = WIN10_BTN_HOVER_BG;
    visuals.widgets.hovered.weak_bg_fill = WIN10_BTN_HOVER_BG;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, WIN10_ACCENT);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, WIN10_BLACK);
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.rounding = Rounding::ZERO;
    visuals.widgets.active.bg_fill = WIN10_BTN_ACTIVE_BG;
    visuals.widgets.active.weak_bg_fill = WIN10_BTN_ACTIVE_BG;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, WIN10_ACCENT_DARK);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, WIN10_BLACK);
    visuals.widgets.active.expansion = 0.0;

    visuals.widgets.open.rounding = Rounding::ZERO;
    visuals.widgets.open.bg_fill = WIN10_MENUBAR_HOVER_BG;
    visuals.widgets.open.weak_bg_fill = WIN10_MENUBAR_HOVER_BG;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, WIN10_MENUBAR_HOVER_BORDER);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, WIN10_BLACK);

    style.visuals = visuals;

    // Tipografía Segoe UI 9pt (12px) por defecto
    style.text_styles.insert(egui::TextStyle::Body, ui_font());
    style.text_styles.insert(egui::TextStyle::Button, ui_font());
    style
        .text_styles
        .insert(egui::TextStyle::Small, FontId::proportional(11.0));
    style
        .text_styles
        .insert(egui::TextStyle::Heading, FontId::proportional(14.0));
    style
        .text_styles
        .insert(egui::TextStyle::Monospace, FontId::monospace(14.5));

    // Barras de desplazamiento planas cuadradas estilo Windows 10
    style.spacing.scroll = egui::style::ScrollStyle {
        floating: false,
        bar_width: 14.0,
        handle_min_length: 24.0,
        bar_inner_margin: 0.0,
        bar_outer_margin: 0.0,
        ..egui::style::ScrollStyle::solid()
    };

    style.spacing.button_padding = Vec2::new(8.0, 3.0);
    style.spacing.item_spacing = Vec2::new(6.0, 4.0);
    style.spacing.menu_margin = Margin::same(2.0);
    style.spacing.window_margin = Margin::same(10.0);

    ctx.set_style(style);
}

/// Estilo de scrollbar personalizado que pinta las barras con los tonos exactos de Windows 10.
pub fn configure_editor_scroll_visuals(ui: &mut Ui) {
    let v = ui.visuals_mut();
    v.extreme_bg_color = WIN10_SCROLL_TRACK;
    v.widgets.inactive.bg_fill = WIN10_SCROLL_THUMB;
    v.widgets.inactive.weak_bg_fill = WIN10_SCROLL_THUMB;
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.hovered.bg_fill = WIN10_SCROLL_HOVER;
    v.widgets.hovered.weak_bg_fill = WIN10_SCROLL_HOVER;
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.active.bg_fill = WIN10_SCROLL_ACTIVE;
    v.widgets.active.weak_bg_fill = WIN10_SCROLL_ACTIVE;
    v.widgets.active.bg_stroke = Stroke::NONE;
}

/// Botón estándar estilo Windows 10 (`#E1E1E1` con borde `#ADADAD`, o resaltado azul si es botón predeterminado).
pub fn win10_button(
    ui: &mut Ui,
    label: &str,
    width: f32,
    enabled: bool,
    is_default: bool,
) -> Response {
    let size = Vec2::new(width, 23.0);
    let (rect, response) = ui.allocate_exact_size(
        size,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );

    if ui.is_rect_visible(rect) {
        let (bg, border, text_color) = if !enabled {
            (
                Color32::from_rgb(204, 204, 204),
                Color32::from_rgb(191, 191, 191),
                WIN10_DISABLED_TEXT,
            )
        } else if response.is_pointer_button_down_on() {
            (WIN10_BTN_ACTIVE_BG, WIN10_ACCENT_DARK, WIN10_BLACK)
        } else if response.hovered() {
            (WIN10_BTN_HOVER_BG, WIN10_ACCENT, WIN10_BLACK)
        } else if is_default {
            (WIN10_BTN_BG, WIN10_ACCENT, WIN10_BLACK)
        } else {
            (WIN10_BTN_BG, WIN10_BTN_BORDER, WIN10_BLACK)
        };

        let stroke_w: f32 = if is_default && enabled && !response.hovered() {
            1.5_f32
        } else {
            1.0_f32
        };

        ui.painter()
            .rect(rect, Rounding::ZERO, bg, Stroke::new(stroke_w, border));
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            ui_font(),
            text_color,
        );
    }

    response
}

/// Elemento de menú desplegable estilo clásico de Windows 10 con columna de marca de verificación y atajo a la derecha.
pub fn win10_menu_item(
    ui: &mut Ui,
    label: &str,
    shortcut: &str,
    enabled: bool,
    checked: Option<bool>,
) -> bool {
    let min_width = ui.available_width().max(220.0);
    let height = 22.0;
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(min_width, height),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );

    if ui.is_rect_visible(rect) {
        if enabled && response.hovered() {
            ui.painter()
                .rect_filled(rect, Rounding::ZERO, WIN10_MENU_HOVER);
        }

        let text_color = if enabled {
            WIN10_BLACK
        } else {
            WIN10_DISABLED_TEXT
        };

        if checked == Some(true) {
            let check_box = Rect::from_min_size(
                egui::pos2(rect.left() + 2.0, rect.top() + 2.0),
                Vec2::new(18.0, 18.0),
            );
            ui.painter().rect(
                check_box,
                Rounding::ZERO,
                Color32::from_rgb(188, 220, 244),
                Stroke::new(1.0_f32, WIN10_ACCENT),
            );
            ui.painter().text(
                check_box.center(),
                egui::Align2::CENTER_CENTER,
                "✓",
                FontId::proportional(11.0),
                WIN10_BLACK,
            );
        }

        ui.painter().text(
            egui::pos2(rect.left() + 28.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            ui_font(),
            text_color,
        );

        if !shortcut.is_empty() {
            ui.painter().text(
                egui::pos2(rect.right() - 14.0, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                shortcut,
                ui_font(),
                text_color,
            );
        }
    }

    let clicked = enabled && response.clicked();
    if clicked {
        ui.close_menu();
    }
    clicked
}

/// Separador horizontal de menú estilo Windows 10.
pub fn win10_menu_separator(ui: &mut Ui) {
    let width = ui.available_width().max(220.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 7.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let y = rect.center().y;
        ui.painter().line_segment(
            [
                egui::pos2(rect.left() + 26.0, y),
                egui::pos2(rect.right() - 4.0, y),
            ],
            Stroke::new(1.0_f32, WIN10_SEPARATOR),
        );
    }
}

/// Caja de texto de una sola línea estilo Windows 10 (fondo blanco, borde gris / azul al enfocar).
pub fn win10_text_input(ui: &mut Ui, value: &mut String, width: f32) -> Response {
    let frame = egui::Frame::none()
        .fill(WIN10_WHITE)
        .stroke(Stroke::new(1.0_f32, WIN10_INPUT_BORDER))
        .inner_margin(Margin::symmetric(4.0, 2.0));

    let inner = frame.show(ui, |ui| {
        ui.add_sized(
            Vec2::new(width, 18.0),
            egui::TextEdit::singleline(value)
                .frame(false)
                .font(ui_font())
                .text_color(WIN10_BLACK),
        )
    });

    if inner.inner.has_focus() {
        ui.painter().rect_stroke(
            inner.response.rect,
            Rounding::ZERO,
            Stroke::new(1.0_f32, WIN10_ACCENT),
        );
    }

    inner.inner
}
