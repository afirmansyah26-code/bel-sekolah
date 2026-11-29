//! Sistem tema Material Design 3 (tonal surfaces + palet warna pilihan)
//! yang diselaraskan dengan disiplin layar aplikasi:
//! - krom tenang (warna aksen hanya untuk aksi utama, pilihan aktif, dan data kunci),
//! - hirarki tombol jelas (Filled -> Tonal -> Secondary -> Text/Ghost tanpa "box soup"),
//! - seluruh pasangan warna lulus WCAG AA (>= 4.5:1 teks normal, >= 3.0:1 batas & fokus).
//! Preferensi disimpan terpisah di `data/theme.json` tanpa mengubah `schedule.json`.

use crate::schedule::Schedule;
use egui::style::{HandleShape, ScrollStyle, Selection, TextCursorStyle, WidgetVisuals, Widgets};
use egui::{
    Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Frame,
    Margin, Pos2, Rect, RichText, Shadow, Stroke, Style, TextStyle, Vec2, Visuals,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Mode tampilan tema: Terang (default kantor siang hari) atau Gelap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
}

impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::Light => "Terang",
            ThemeMode::Dark => "Gelap",
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        }
    }
}

/// Pilihan palet warna Material Design 3 berbasis tonal surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemePalette {
    #[default]
    Blue,
    Emerald,
    Indigo,
    Terracotta,
    Slate,
}

impl ThemePalette {
    pub const ALL: [ThemePalette; 5] = [
        ThemePalette::Blue,
        ThemePalette::Emerald,
        ThemePalette::Indigo,
        ThemePalette::Terracotta,
        ThemePalette::Slate,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThemePalette::Blue => "Biru Sekolah",
            ThemePalette::Emerald => "Hijau Zamrud",
            ThemePalette::Indigo => "Nila",
            ThemePalette::Terracotta => "Terakota",
            ThemePalette::Slate => "Batu Sabak",
        }
    }
}

/// Pilihan jenis huruf (font) antarmuka & angka jam.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeFont {
    #[default]
    Roboto,
    Bahnschrift,
    Lato,
    SegoeUi,
}

impl ThemeFont {
    pub const ALL: [ThemeFont; 4] = [
        ThemeFont::Roboto,
        ThemeFont::Bahnschrift,
        ThemeFont::Lato,
        ThemeFont::SegoeUi,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThemeFont::Roboto => "Roboto",
            ThemeFont::Bahnschrift => "Bahnschrift",
            ThemeFont::Lato => "Lato",
            ThemeFont::SegoeUi => "Segoe UI",
        }
    }
}

/// Preset penyesuaian resolusi dan skala antarmuka untuk berbagai monitor/TV sekolah.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DisplayPreset {
    #[default]
    Auto,
    Hd768,
    FullHd1080,
    LargeTv,
}

impl DisplayPreset {
    pub const ALL: [DisplayPreset; 4] = [
        DisplayPreset::Auto,
        DisplayPreset::Hd768,
        DisplayPreset::FullHd1080,
        DisplayPreset::LargeTv,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DisplayPreset::Auto => "Otomatis",
            DisplayPreset::Hd768 => "HD 1360x768",
            DisplayPreset::FullHd1080 => "Full HD 1080p",
            DisplayPreset::LargeTv => "TV Besar",
        }
    }

    pub fn zoom_factor(self) -> f32 {
        match self {
            DisplayPreset::Auto => 1.0,
            DisplayPreset::Hd768 => 0.88,
            DisplayPreset::FullHd1080 => 1.0,
            DisplayPreset::LargeTv => 1.15,
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            DisplayPreset::Auto => {
                "Skala 100% — otomatis merapatkan Dashboard bila tinggi layar di bawah 700 px."
            }
            DisplayPreset::Hd768 => {
                "Skala kompak 88% untuk layar 1280x720 / 1360x768 / 1366x768 agar seluruh Dashboard muat tanpa terpotong."
            }
            DisplayPreset::FullHd1080 => {
                "Skala standar 100% — proporsional dan lega untuk layar Full HD 1920x1080."
            }
            DisplayPreset::LargeTv => {
                "Skala besar 115% — teks, jam, dan jadwal lebih jelas dibaca dari jarak jauh."
            }
        }
    }
}

/// Konfigurasi tema aktif yang disimpan di `data/theme.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ThemeConfig {
    pub palette: ThemePalette,
    pub mode: ThemeMode,
    pub font: ThemeFont,
    pub display: DisplayPreset,
}

/// Token warna lengkap Material Design 3 untuk satu kombinasi palet dan mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaletteTokens {
    pub dark_mode: bool,
    // Permukaan bertingkat (Material 3 tonal surface ramp)
    pub bg: Color32,
    pub surface_container_low: Color32,
    pub surface_container: Color32,
    pub surface_container_high: Color32,
    pub surface_input: Color32,
    pub row_rule: Color32,
    // Teks di atas permukaan
    pub on_surface: Color32,
    pub on_surface_variant: Color32,
    // Aksen utama (selektif: CTA utama, fokus, indikator data utama)
    pub primary: Color32,
    pub primary_hover: Color32,
    pub on_primary: Color32,
    pub primary_container: Color32,
    pub on_primary_container: Color32,
    // Garis batas dan cincin fokus keyboard
    pub outline: Color32,
    pub outline_variant: Color32,
    pub focus_ring: Color32,
    // Status semantik (error, bel darurat, peringatan/jeda)
    pub error: Color32,
    pub emergency_bg: Color32,
    pub emergency_hover: Color32,
    pub on_emergency: Color32,
    pub warning: Color32,
    pub warning_container: Color32,
    pub on_warning_container: Color32,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

impl ThemeConfig {
    pub fn path() -> PathBuf {
        let active = Schedule::data_path();
        active.with_file_name("theme.json")
    }

    pub fn load() -> Self {
        Self::load_from(&Self::path())
    }

    pub fn load_from(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let _ = self.save_to(&Self::path());
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| format!("gagal membuat folder: {e}"))?;
            }
        }
        let json =
            serde_json::to_string_pretty(self).map_err(|e| format!("gagal serialisasi: {e}"))?;
        fs::write(path, json).map_err(|e| format!("gagal menulis file tema: {e}"))
    }

    pub fn tokens(&self) -> PaletteTokens {
        tokens_for(self.palette, self.mode)
    }

    /// Terapkan token Material Design 3 ke `egui::Context`.
    pub fn apply(&self, ctx: &egui::Context) {
        let t = self.tokens();
        let mut style = Style::default();

        // Skala tipografi layar aplikasi yang rapi: 11.5 / 13.5 / 16 / 20.
        style.text_styles.insert(
            TextStyle::Small,
            FontId::new(11.5, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Body,
            FontId::new(13.5, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Button,
            FontId::new(13.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(18.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(13.0, FontFamily::Monospace),
        );

        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.button_padding = Vec2::new(10.0, 5.0);
        style.spacing.interact_size = Vec2::new(32.0, 28.0);
        style.spacing.window_margin = Margin::same(16);
        style.spacing.menu_margin = Margin::same(8);
        style.spacing.icon_width = 16.0;
        style.spacing.icon_width_inner = 9.0;
        style.spacing.icon_spacing = 7.0;
        style.spacing.slider_rail_height = 6.0;
        style.spacing.scroll = ScrollStyle::thin();

        let mut visuals = if t.dark_mode {
            Visuals::dark()
        } else {
            Visuals::light()
        };

        visuals.dark_mode = t.dark_mode;
        visuals.override_text_color = Some(t.on_surface);
        visuals.panel_fill = t.bg;
        visuals.window_fill = t.surface_container_low;
        visuals.window_stroke = Stroke::new(1.0_f32, t.outline_variant);
        // Hirarki radius ketat (bimodal app-screen): checkbox/chip 4, kontrol 6, kartu 10, dialog 12.
        visuals.window_corner_radius = CornerRadius::same(12);
        visuals.menu_corner_radius = CornerRadius::same(8);
        visuals.faint_bg_color = t.row_rule;
        visuals.extreme_bg_color = t.surface_input;
        visuals.code_bg_color = t.surface_container;
        visuals.hyperlink_color = t.primary;
        visuals.warn_fg_color = t.warning;
        visuals.error_fg_color = t.error;
        visuals.striped = false;
        visuals.slider_trailing_fill = true;
        visuals.handle_shape = HandleShape::Circle;
        visuals.interact_cursor = Some(CursorIcon::PointingHand);

        // Bayangan hanya pada overlay mengambang (dialog & menu popup).
        let shadow_alpha = if t.dark_mode { 115 } else { 28 };
        visuals.window_shadow = Shadow {
            offset: [0, 8],
            blur: 20,
            spread: 0,
            color: Color32::from_black_alpha(shadow_alpha),
        };
        visuals.popup_shadow = Shadow {
            offset: [0, 4],
            blur: 12,
            spread: 0,
            color: Color32::from_black_alpha(shadow_alpha),
        };

        visuals.selection = Selection {
            bg_fill: t.primary_container,
            stroke: Stroke::new(2.0_f32, t.focus_ring),
        };
        visuals.text_cursor = TextCursorStyle {
            stroke: Stroke::new(2.0_f32, t.primary),
            ..Default::default()
        };

        // Radius 4px pada widget default menjaga checkbox tetap kotak membulat (bukan lingkaran!)
        // dan tombol kecil tidak berubah jadi kapsul.
        let control_radius = CornerRadius::same(4);

        visuals.widgets = Widgets {
            noninteractive: WidgetVisuals {
                bg_fill: t.surface_container,
                weak_bg_fill: t.bg,
                bg_stroke: Stroke::new(1.0_f32, t.outline_variant),
                corner_radius: control_radius,
                fg_stroke: Stroke::new(1.0_f32, t.on_surface),
                expansion: 0.0,
            },
            inactive: WidgetVisuals {
                bg_fill: t.surface_container,
                weak_bg_fill: t.surface_container_low,
                bg_stroke: Stroke::new(1.0_f32, t.outline),
                corner_radius: control_radius,
                fg_stroke: Stroke::new(1.0_f32, t.on_surface),
                expansion: 0.0,
            },
            hovered: WidgetVisuals {
                bg_fill: t.surface_container_high,
                weak_bg_fill: t.surface_container_high,
                bg_stroke: Stroke::new(1.25_f32, t.primary),
                corner_radius: control_radius,
                fg_stroke: Stroke::new(1.5_f32, t.on_surface),
                expansion: 0.0,
            },
            active: WidgetVisuals {
                bg_fill: t.primary_container,
                weak_bg_fill: t.primary_container,
                bg_stroke: Stroke::new(2.0_f32, t.focus_ring),
                corner_radius: control_radius,
                fg_stroke: Stroke::new(1.5_f32, t.on_primary_container),
                expansion: 0.0,
            },
            open: WidgetVisuals {
                bg_fill: t.surface_container_high,
                weak_bg_fill: t.surface_container_high,
                bg_stroke: Stroke::new(1.5_f32, t.primary),
                corner_radius: control_radius,
                fg_stroke: Stroke::new(1.5_f32, t.on_surface),
                expansion: 0.0,
            },
        };

        style.visuals = visuals;
        ctx.set_style(style);
        ctx.set_zoom_factor(self.display.zoom_factor());
    }
}

/// Cari file font TTF di folder font user Windows, sistem Windows, atau `assets/fonts`.
#[cfg(windows)]
fn load_windows_font(candidates: &[&str]) -> Option<Vec<u8>> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        dirs.push(PathBuf::from(local).join(r"Microsoft\Windows\Fonts"));
    }
    dirs.push(PathBuf::from(r"C:\Windows\Fonts"));
    dirs.push(PathBuf::from("assets/fonts"));

    for file in candidates {
        for dir in &dirs {
            let path = dir.join(file);
            if let Ok(bytes) = fs::read(&path) {
                return Some(bytes);
            }
        }
    }
    None
}

/// Terapkan jenis font terpilih (UI + angka jam tabular) ke `egui::Context`,
/// tetap mempertahankan font bawaan egui di belakang sebagai fallback simbol.
pub fn apply_fonts(ctx: &egui::Context, font: ThemeFont) {
    #[cfg(windows)]
    {
        let (ui_candidates, num_candidates): (&[&str], &[&str]) = match font {
            ThemeFont::Roboto => (
                &["Roboto-Regular.ttf", "bahnschrift.ttf", "segoeui.ttf"],
                &["Roboto-Medium.ttf", "Roboto-Bold.ttf", "bahnschrift.ttf", "consola.ttf"],
            ),
            ThemeFont::Bahnschrift => (
                &["bahnschrift.ttf", "Roboto-Regular.ttf", "segoeui.ttf"],
                &["bahnschrift.ttf", "Roboto-Medium.ttf", "consola.ttf"],
            ),
            ThemeFont::Lato => (
                &["Lato-Regular.ttf", "Roboto-Regular.ttf", "segoeui.ttf"],
                &["Lato-Bold.ttf", "Lato-Regular.ttf", "bahnschrift.ttf", "consola.ttf"],
            ),
            ThemeFont::SegoeUi => (
                &["segoeui.ttf", "Roboto-Regular.ttf"],
                &["consola.ttf", "bahnschrift.ttf", "segoeuib.ttf"],
            ),
        };

        let mut fonts = FontDefinitions::default();
        if let Some(bytes) = load_windows_font(ui_candidates) {
            fonts
                .font_data
                .insert("app_ui_font".to_owned(), FontData::from_owned(bytes).into());
            if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
                family.insert(0, "app_ui_font".to_owned());
            }
        }
        if let Some(bytes) = load_windows_font(num_candidates) {
            fonts
                .font_data
                .insert("app_num_font".to_owned(), FontData::from_owned(bytes).into());
            if let Some(family) = fonts.families.get_mut(&FontFamily::Monospace) {
                family.insert(0, "app_num_font".to_owned());
            }
        }
        ctx.set_fonts(fonts);
    }
    #[cfg(not(windows))]
    {
        let _ = (ctx, font);
    }
}

/// Gambar ikon bel vektor sederhana sebagai identitas produk Bel Sekolah (tanpa emoji).
pub fn paint_bell_mark(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::hover());
    let p = ui.painter();
    let cx = rect.center().x;
    let stroke = Stroke::new(1.75_f32, color);

    // Kubah lonceng
    p.rect_stroke(
        Rect::from_min_max(
            Pos2::new(cx - 5.5, rect.top() + 3.5),
            Pos2::new(cx + 5.5, rect.bottom() - 5.0),
        ),
        CornerRadius {
            nw: 6,
            ne: 6,
            sw: 1,
            se: 1,
        },
        stroke,
        egui::StrokeKind::Middle,
    );
    // Bibir bawah lonceng
    p.line_segment(
        [
            Pos2::new(cx - 7.5, rect.bottom() - 5.0),
            Pos2::new(cx + 7.5, rect.bottom() - 5.0),
        ],
        stroke,
    );
    // Bandul bawah & puncak atas
    p.circle_filled(Pos2::new(cx, rect.bottom() - 2.3), 1.6, color);
    p.circle_filled(Pos2::new(cx, rect.top() + 2.2), 1.2, color);
}

/// Tombol aksi utama tunggal per layar (Material 3 Filled Button).
pub fn filled_button<'a>(label: &'a str, t: &PaletteTokens) -> egui::Button<'a> {
    egui::Button::new(RichText::new(label).color(t.on_primary).strong())
        .fill(t.primary)
        .stroke(Stroke::new(1.0_f32, t.primary))
        .corner_radius(CornerRadius::same(6))
}

/// Tombol sekunder tenang (permukaan rendah + border hairline halus).
pub fn secondary_button<'a>(label: &'a str, t: &PaletteTokens) -> egui::Button<'a> {
    egui::Button::new(RichText::new(label).color(t.on_surface))
        .fill(t.surface_container_low)
        .stroke(Stroke::new(1.0_f32, t.outline_variant))
        .corner_radius(CornerRadius::same(6))
}

/// Tombol tonal penekanan sedang (mis. pilihan aktif).
pub fn tonal_button<'a>(label: &'a str, t: &PaletteTokens) -> egui::Button<'a> {
    egui::Button::new(RichText::new(label).color(t.on_primary_container).strong())
        .fill(t.primary_container)
        .stroke(Stroke::new(1.0_f32, t.outline_variant))
        .corner_radius(CornerRadius::same(6))
}

/// Tombol aksi baris tabel bergaya Material 3 compact pill/chip dengan outline halus.
pub fn row_pill_button<'a>(
    label: &'a str,
    danger: bool,
    accented: bool,
    t: &PaletteTokens,
) -> egui::Button<'a> {
    let (fill, border, fg) = if danger {
        let bg = if t.dark_mode {
            Color32::from_rgba_unmultiplied(242, 139, 130, 26)
        } else {
            Color32::from_rgba_unmultiplied(179, 38, 30, 18)
        };
        (bg, t.error, t.error)
    } else if accented {
        (t.primary_container, t.primary, t.on_primary_container)
    } else {
        (t.surface_container, t.outline_variant, t.on_surface)
    };
    egui::Button::new(RichText::new(label).size(11.5).color(fg))
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(11))
        .min_size(Vec2::new(0.0, 22.0))
}

/// Filter chip Material Design 3 yang dapat diklik dengan lebar terkunci (untuk pilihan hari).
pub fn filter_chip(
    ui: &mut egui::Ui,
    label: &str,
    width: f32,
    selected: bool,
    enabled: bool,
    t: &PaletteTokens,
) -> egui::Response {
    let (fill, border, fg) = if selected {
        (t.primary_container, t.primary, t.on_primary_container)
    } else {
        (t.surface_container, t.outline_variant, t.on_surface_variant)
    };
    let text = if selected {
        RichText::new(label).size(12.5).strong().color(fg)
    } else {
        RichText::new(label).size(12.5).color(fg)
    };
    ui.add_enabled(
        enabled,
        egui::Button::new(text)
            .fill(fill)
            .stroke(Stroke::new(if selected { 1.25_f32 } else { 1.0_f32 }, border))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(width, 30.0)),
    )
}

/// Toggle Switch bergaya Material Design 3 (track kapsul + thumb bulat).
pub fn material_switch(
    ui: &mut egui::Ui,
    on: &mut bool,
    enabled: bool,
    t: &PaletteTokens,
) -> egui::Response {
    let desired = Vec2::new(40.0, 22.0);
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, mut resp) = ui.allocate_exact_size(desired, sense);
    if enabled && resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }

    let p = ui.painter();
    let radius = CornerRadius::same(11);
    let (track_fill, track_stroke, thumb_fill, thumb_r, thumb_x) = if *on {
        (
            t.primary,
            Stroke::new(1.0_f32, t.primary),
            t.on_primary,
            7.5_f32,
            rect.right() - 11.0,
        )
    } else {
        (
            t.surface_container_high,
            Stroke::new(1.5_f32, t.outline),
            t.outline,
            6.0_f32,
            rect.left() + 11.0,
        )
    };

    p.rect(rect, radius, track_fill, track_stroke, egui::StrokeKind::Inside);
    if enabled && resp.has_focus() {
        p.rect_stroke(
            rect.expand(2.0),
            CornerRadius::same(13),
            Stroke::new(2.0_f32, t.focus_ring),
            egui::StrokeKind::Outside,
        );
    }
    p.circle_filled(Pos2::new(thumb_x, rect.center().y), thumb_r, thumb_fill);
    resp
}

/// Tombol teks tanpa kotak border (untuk tautan sekunder/utilitas sidebar).
pub fn text_action_button(
    ui: &mut egui::Ui,
    label: &str,
    enabled: bool,
    danger: bool,
    t: &PaletteTokens,
) -> egui::Response {
    let text_color = if !enabled {
        t.outline
    } else if danger {
        t.error
    } else {
        t.on_surface_variant
    };
    let btn = egui::Button::new(RichText::new(label).size(12.0).color(text_color))
        .frame(false)
        .corner_radius(CornerRadius::same(4));
    let resp = ui.add_enabled(enabled, btn);
    if enabled && resp.hovered() {
        let hover_bg = if danger {
            if t.dark_mode {
                Color32::from_rgba_unmultiplied(242, 139, 130, 32)
            } else {
                Color32::from_rgba_unmultiplied(179, 38, 30, 22)
            }
        } else {
            t.surface_container_high
        };
        ui.painter()
            .rect_filled(resp.rect.expand2(Vec2::new(4.0, 2.0)), CornerRadius::same(4), hover_bg);
        ui.painter().text(
            resp.rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            FontId::proportional(12.0),
            if danger { t.error } else { t.on_surface },
        );
    }
    resp
}

/// Item navigasi sidebar (pil netral saat aktif, hover halus, fokus keyboard 2px).
pub fn sidebar_nav_item(
    ui: &mut egui::Ui,
    label: &str,
    badge: Option<&str>,
    selected: bool,
    t: &PaletteTokens,
) -> egui::Response {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 32.0), egui::Sense::click());
    let hovered = resp.hovered();
    let focused = resp.has_focus();

    let bg = if selected {
        t.surface_container_high
    } else if hovered {
        t.surface_container
    } else {
        Color32::TRANSPARENT
    };
    let fg = if selected {
        t.on_surface
    } else if hovered {
        t.on_surface
    } else {
        t.on_surface_variant
    };

    let painter = ui.painter();
    if bg != Color32::TRANSPARENT {
        painter.rect_filled(rect, CornerRadius::same(6), bg);
    }
    if focused {
        painter.rect_stroke(
            rect,
            CornerRadius::same(6),
            Stroke::new(2.0_f32, t.focus_ring),
            egui::StrokeKind::Inside,
        );
    }

    // Aksen titik kecil 4px di kiri item aktif sebagai penanda tenang.
    if selected {
        painter.circle_filled(Pos2::new(rect.left() + 10.0, rect.center().y), 3.0, t.primary);
    }

    painter.text(
        Pos2::new(rect.left() + 20.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.5),
        fg,
    );

    if let Some(b) = badge {
        painter.text(
            Pos2::new(rect.right() - 10.0, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            b,
            FontId::proportional(11.5),
            if selected {
                t.on_surface
            } else {
                t.on_surface_variant
            },
        );
    }

    resp
}

/// Tombol Bel Darurat dengan kontras tinggi pada mode Terang maupun Gelap.
pub fn emergency_button<'a>(label: &'a str, t: &PaletteTokens) -> egui::Button<'a> {
    egui::Button::new(RichText::new(label).color(t.on_emergency).strong())
        .fill(t.emergency_bg)
        .stroke(Stroke::new(1.0_f32, t.emergency_hover))
        .corner_radius(CornerRadius::same(6))
}

/// Tombol status peringatan/kunci (contoh: Buka Kunci PIN, Hentikan Jeda).
pub fn warning_button<'a>(label: &'a str, t: &PaletteTokens) -> egui::Button<'a> {
    egui::Button::new(RichText::new(label).color(t.on_warning_container).strong())
        .fill(t.warning_container)
        .stroke(Stroke::new(1.0_f32, t.warning))
        .corner_radius(CornerRadius::same(6))
}

/// Frame kartu utama datar (permukaan rendah, radius 10px, border 1px halus, tanpa bayangan).
pub fn card_frame(t: &PaletteTokens) -> Frame {
    Frame::new()
        .fill(t.surface_container_low)
        .stroke(Stroke::new(1.0_f32, t.outline_variant))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(14, 12))
}

/// Frame kartu tonal penekanan (untuk ringkasan Bel Berikutnya & well pengaturan).
pub fn tonal_card_frame(t: &PaletteTokens, radius: u8) -> Frame {
    Frame::new()
        .fill(t.surface_container)
        .stroke(Stroke::new(1.0_f32, t.outline_variant))
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(Margin::symmetric(14, 12))
}

/// Label status fungsional berbentuk chip sudut 4px.
pub fn status_chip(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32) {
    Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(fg).strong().size(11.5));
        });
}

/// Gambar garis pembatas 1px penuh yang sangat halus (untuk baris tabel & bagian pengaturan).
pub fn paint_hairline(ui: &mut egui::Ui, color: Color32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), egui::Sense::hover());
    ui.painter().line_segment(
        [
            Pos2::new(rect.left(), rect.center().y),
            Pos2::new(rect.right(), rect.center().y),
        ],
        Stroke::new(1.0_f32, color),
    );
}

/// Hitung token lengkap Material Design 3 untuk kombinasi palet & mode.
pub fn tokens_for(palette: ThemePalette, mode: ThemeMode) -> PaletteTokens {
    let dark = mode == ThemeMode::Dark;

    let (
        error,
        emergency_bg,
        emergency_hover,
        on_emergency,
        warning,
        warning_container,
        on_warning_container,
    ) = if dark {
        (
            rgb(0xFF, 0x9A, 0x92),
            rgb(0xF2, 0x8B, 0x82),
            rgb(0xFF, 0xA6, 0x9E),
            rgb(0x3B, 0x05, 0x05),
            rgb(0xF7, 0xBE, 0x59),
            rgb(0x4A, 0x32, 0x08),
            rgb(0xFF, 0xE0, 0xA3),
        )
    } else {
        (
            rgb(0xB3, 0x26, 0x1E),
            rgb(0xB3, 0x26, 0x1E),
            rgb(0x94, 0x1E, 0x17),
            rgb(0xFF, 0xFF, 0xFF),
            rgb(0x8A, 0x48, 0x00),
            rgb(0xFC, 0xE8, 0xC5),
            rgb(0x4A, 0x25, 0x00),
        )
    };

    match (palette, mode) {
        (ThemePalette::Blue, ThemeMode::Light) => PaletteTokens {
            dark_mode: false,
            bg: rgb(0xF6, 0xF8, 0xFC),
            surface_container_low: rgb(0xFF, 0xFF, 0xFF),
            surface_container: rgb(0xED, 0xF1, 0xF8),
            surface_container_high: rgb(0xE1, 0xE8, 0xF4),
            surface_input: rgb(0xFF, 0xFF, 0xFF),
            row_rule: rgb(0xE8, 0xED, 0xF5),
            on_surface: rgb(0x18, 0x1C, 0x23),
            on_surface_variant: rgb(0x43, 0x4B, 0x5B),
            primary: rgb(0x1A, 0x56, 0xC4),
            primary_hover: rgb(0x14, 0x45, 0xA3),
            on_primary: rgb(0xFF, 0xFF, 0xFF),
            primary_container: rgb(0xD6, 0xE3, 0xFF),
            on_primary_container: rgb(0x0C, 0x2A, 0x63),
            outline: rgb(0x6F, 0x78, 0x89),
            outline_variant: rgb(0xD4, 0xDC, 0xE8),
            focus_ring: rgb(0x1A, 0x56, 0xC4),
            error,
            emergency_bg,
            emergency_hover,
            on_emergency,
            warning,
            warning_container,
            on_warning_container,
        },
        (ThemePalette::Blue, ThemeMode::Dark) => PaletteTokens {
            dark_mode: true,
            bg: rgb(0x11, 0x14, 0x1A),
            surface_container_low: rgb(0x17, 0x1B, 0x23),
            surface_container: rgb(0x1E, 0x24, 0x2F),
            surface_container_high: rgb(0x28, 0x30, 0x3F),
            surface_input: rgb(0x0E, 0x11, 0x17),
            row_rule: rgb(0x22, 0x28, 0x34),
            on_surface: rgb(0xE4, 0xE8, 0xF1),
            on_surface_variant: rgb(0xAE, 0xB8, 0xCA),
            primary: rgb(0x8F, 0xB8, 0xFF),
            primary_hover: rgb(0xA9, 0xC8, 0xFF),
            on_primary: rgb(0x0B, 0x22, 0x4C),
            primary_container: rgb(0x1F, 0x3B, 0x6E),
            on_primary_container: rgb(0xDA, 0xE6, 0xFF),
            outline: rgb(0x84, 0x8F, 0xA4),
            outline_variant: rgb(0x2B, 0x33, 0x42),
            focus_ring: rgb(0x8F, 0xB8, 0xFF),
            error,
            emergency_bg,
            emergency_hover,
            on_emergency,
            warning,
            warning_container,
            on_warning_container,
        },
        (ThemePalette::Emerald, ThemeMode::Light) => PaletteTokens {
            dark_mode: false,
            bg: rgb(0xF5, 0xF9, 0xF7),
            surface_container_low: rgb(0xFF, 0xFF, 0xFF),
            surface_container: rgb(0xE9, 0xF2, 0xEE),
            surface_container_high: rgb(0xDC, 0xEA, 0xE4),
            surface_input: rgb(0xFF, 0xFF, 0xFF),
            row_rule: rgb(0xE3, 0xEE, 0xE9),
            on_surface: rgb(0x16, 0x20, 0x1C),
            on_surface_variant: rgb(0x3F, 0x50, 0x49),
            primary: rgb(0x0E, 0x6B, 0x5C),
            primary_hover: rgb(0x0A, 0x56, 0x4A),
            on_primary: rgb(0xFF, 0xFF, 0xFF),
            primary_container: rgb(0xCB, 0xEC, 0xE4),
            on_primary_container: rgb(0x07, 0x38, 0x30),
            outline: rgb(0x69, 0x7B, 0x74),
            outline_variant: rgb(0xCD, 0xDD, 0xD6),
            focus_ring: rgb(0x0E, 0x6B, 0x5C),
            error,
            emergency_bg,
            emergency_hover,
            on_emergency,
            warning,
            warning_container,
            on_warning_container,
        },
        (ThemePalette::Emerald, ThemeMode::Dark) => PaletteTokens {
            dark_mode: true,
            bg: rgb(0x10, 0x16, 0x14),
            surface_container_low: rgb(0x16, 0x1E, 0x1B),
            surface_container: rgb(0x1D, 0x27, 0x23),
            surface_container_high: rgb(0x26, 0x34, 0x2F),
            surface_input: rgb(0x0D, 0x12, 0x10),
            row_rule: rgb(0x21, 0x2C, 0x28),
            on_surface: rgb(0xE1, 0xEC, 0xE7),
            on_surface_variant: rgb(0xA9, 0xBD, 0xB5),
            primary: rgb(0x73, 0xD6, 0xC4),
            primary_hover: rgb(0x91, 0xE2, 0xD3),
            on_primary: rgb(0x06, 0x32, 0x2A),
            primary_container: rgb(0x16, 0x4A, 0x41),
            on_primary_container: rgb(0xCE, 0xEF, 0xE8),
            outline: rgb(0x7F, 0x94, 0x8C),
            outline_variant: rgb(0x2A, 0x38, 0x33),
            focus_ring: rgb(0x73, 0xD6, 0xC4),
            error,
            emergency_bg,
            emergency_hover,
            on_emergency,
            warning,
            warning_container,
            on_warning_container,
        },
        (ThemePalette::Indigo, ThemeMode::Light) => PaletteTokens {
            dark_mode: false,
            bg: rgb(0xF7, 0xF7, 0xFC),
            surface_container_low: rgb(0xFF, 0xFF, 0xFF),
            surface_container: rgb(0xEE, 0xEF, 0xF9),
            surface_container_high: rgb(0xE3, 0xE5, 0xF5),
            surface_input: rgb(0xFF, 0xFF, 0xFF),
            row_rule: rgb(0xE9, 0xEA, 0xF5),
            on_surface: rgb(0x19, 0x1B, 0x26),
            on_surface_variant: rgb(0x47, 0x4A, 0x5E),
            primary: rgb(0x43, 0x4C, 0xB5),
            primary_hover: rgb(0x35, 0x3D, 0x99),
            on_primary: rgb(0xFF, 0xFF, 0xFF),
            primary_container: rgb(0xDD, 0xE0, 0xFF),
            on_primary_container: rgb(0x18, 0x1F, 0x63),
            outline: rgb(0x71, 0x74, 0x8A),
            outline_variant: rgb(0xD5, 0xD7, 0xE8),
            focus_ring: rgb(0x43, 0x4C, 0xB5),
            error,
            emergency_bg,
            emergency_hover,
            on_emergency,
            warning,
            warning_container,
            on_warning_container,
        },
        (ThemePalette::Indigo, ThemeMode::Dark) => PaletteTokens {
            dark_mode: true,
            bg: rgb(0x12, 0x13, 0x1B),
            surface_container_low: rgb(0x18, 0x1A, 0x24),
            surface_container: rgb(0x20, 0x22, 0x30),
            surface_container_high: rgb(0x2A, 0x2D, 0x3F),
            surface_input: rgb(0x0E, 0x0F, 0x16),
            row_rule: rgb(0x24, 0x27, 0x37),
            on_surface: rgb(0xE5, 0xE6, 0xF2),
            on_surface_variant: rgb(0xB1, 0xB4, 0xCA),
            primary: rgb(0xB4, 0xBC, 0xFF),
            primary_hover: rgb(0xC7, 0xCD, 0xFF),
            on_primary: rgb(0x16, 0x1C, 0x5E),
            primary_container: rgb(0x2E, 0x35, 0x7A),
            on_primary_container: rgb(0xE0, 0xE3, 0xFF),
            outline: rgb(0x86, 0x89, 0xA1),
            outline_variant: rgb(0x2E, 0x32, 0x46),
            focus_ring: rgb(0xB4, 0xBC, 0xFF),
            error,
            emergency_bg,
            emergency_hover,
            on_emergency,
            warning,
            warning_container,
            on_warning_container,
        },
        (ThemePalette::Terracotta, ThemeMode::Light) => PaletteTokens {
            dark_mode: false,
            bg: rgb(0xFB, 0xF8, 0xF6),
            surface_container_low: rgb(0xFF, 0xFF, 0xFF),
            surface_container: rgb(0xF4, 0xEC, 0xE8),
            surface_container_high: rgb(0xEB, 0xE0, 0xDA),
            surface_input: rgb(0xFF, 0xFF, 0xFF),
            row_rule: rgb(0xEF, 0xE6, 0xE1),
            on_surface: rgb(0x23, 0x1A, 0x17),
            on_surface_variant: rgb(0x58, 0x47, 0x41),
            primary: rgb(0xA3, 0x3D, 0x1B),
            primary_hover: rgb(0x87, 0x31, 0x14),
            on_primary: rgb(0xFF, 0xFF, 0xFF),
            primary_container: rgb(0xFF, 0xDB, 0xD0),
            on_primary_container: rgb(0x52, 0x19, 0x06),
            outline: rgb(0x82, 0x70, 0x6A),
            outline_variant: rgb(0xE2, 0xD5, 0xCF),
            focus_ring: rgb(0xA3, 0x3D, 0x1B),
            error,
            emergency_bg,
            emergency_hover,
            on_emergency,
            warning,
            warning_container,
            on_warning_container,
        },
        (ThemePalette::Terracotta, ThemeMode::Dark) => PaletteTokens {
            dark_mode: true,
            bg: rgb(0x19, 0x13, 0x11),
            surface_container_low: rgb(0x21, 0x1A, 0x17),
            surface_container: rgb(0x2A, 0x21, 0x1E),
            surface_container_high: rgb(0x36, 0x2B, 0x27),
            surface_input: rgb(0x14, 0x0F, 0x0E),
            row_rule: rgb(0x2F, 0x25, 0x22),
            on_surface: rgb(0xF1, 0xE6, 0xE2),
            on_surface_variant: rgb(0xC8, 0xB5, 0xAE),
            primary: rgb(0xFF, 0xB5, 0x9C),
            primary_hover: rgb(0xFF, 0xC7, 0xB4),
            on_primary: rgb(0x4F, 0x18, 0x06),
            primary_container: rgb(0x70, 0x29, 0x11),
            on_primary_container: rgb(0xFF, 0xDB, 0xD0),
            outline: rgb(0x9D, 0x8A, 0x83),
            outline_variant: rgb(0x3E, 0x32, 0x2D),
            focus_ring: rgb(0xFF, 0xB5, 0x9C),
            error,
            emergency_bg,
            emergency_hover,
            on_emergency,
            warning,
            warning_container,
            on_warning_container,
        },
        (ThemePalette::Slate, ThemeMode::Light) => PaletteTokens {
            dark_mode: false,
            bg: rgb(0xF6, 0xF8, 0xF9),
            surface_container_low: rgb(0xFF, 0xFF, 0xFF),
            surface_container: rgb(0xEC, 0xEF, 0xF2),
            surface_container_high: rgb(0xE1, 0xE6, 0xEB),
            surface_input: rgb(0xFF, 0xFF, 0xFF),
            row_rule: rgb(0xE7, 0xEC, 0xF0),
            on_surface: rgb(0x18, 0x1D, 0x22),
            on_surface_variant: rgb(0x45, 0x4F, 0x59),
            primary: rgb(0x2F, 0x4F, 0x6B),
            primary_hover: rgb(0x23, 0x3E, 0x55),
            on_primary: rgb(0xFF, 0xFF, 0xFF),
            primary_container: rgb(0xD4, 0xE4, 0xF2),
            on_primary_container: rgb(0x11, 0x28, 0x3B),
            outline: rgb(0x6E, 0x78, 0x82),
            outline_variant: rgb(0xD3, 0xDA, 0xE0),
            focus_ring: rgb(0x2F, 0x4F, 0x6B),
            error,
            emergency_bg,
            emergency_hover,
            on_emergency,
            warning,
            warning_container,
            on_warning_container,
        },
        (ThemePalette::Slate, ThemeMode::Dark) => PaletteTokens {
            dark_mode: true,
            bg: rgb(0x12, 0x15, 0x18),
            surface_container_low: rgb(0x18, 0x1C, 0x20),
            surface_container: rgb(0x1F, 0x25, 0x2B),
            surface_container_high: rgb(0x29, 0x31, 0x39),
            surface_input: rgb(0x0E, 0x11, 0x13),
            row_rule: rgb(0x23, 0x2A, 0x31),
            on_surface: rgb(0xE3, 0xE8, 0xEC),
            on_surface_variant: rgb(0xAE, 0xB8, 0xC2),
            primary: rgb(0x9C, 0xC2, 0xE4),
            primary_hover: rgb(0xB4, 0xD3, 0xEE),
            on_primary: rgb(0x10, 0x26, 0x38),
            primary_container: rgb(0x23, 0x3E, 0x54),
            on_primary_container: rgb(0xD6, 0xE7, 0xF5),
            outline: rgb(0x84, 0x8F, 0x9A),
            outline_variant: rgb(0x2C, 0x35, 0x3E),
            focus_ring: rgb(0x9C, 0xC2, 0xE4),
            error,
            emergency_bg,
            emergency_hover,
            on_emergency,
            warning,
            warning_container,
            on_warning_container,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relative_luminance(c: Color32) -> f64 {
        let lin = |v: u8| {
            let s = v as f64 / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
    }

    fn contrast_ratio(a: Color32, b: Color32) -> f64 {
        let l1 = relative_luminance(a);
        let l2 = relative_luminance(b);
        let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn theme_config_roundtrips_json_and_defaults_safely() {
        let path = std::env::temp_dir().join("bel-sekolah-test-theme.json");
        let _ = fs::remove_file(&path);

        assert_eq!(ThemeConfig::load_from(&path), ThemeConfig::default());

        let cfg = ThemeConfig {
            palette: ThemePalette::Emerald,
            mode: ThemeMode::Dark,
            font: ThemeFont::Bahnschrift,
            display: DisplayPreset::Hd768,
        };
        cfg.save_to(&path).expect("simpan tema harus sukses");
        assert_eq!(ThemeConfig::load_from(&path), cfg);
        assert!((cfg.display.zoom_factor() - 0.88).abs() < 1e-6);

        // File theme.json lama tanpa field `display` tetap termuat aman dengan default Auto.
        fs::write(&path, r#"{"palette":"blue","mode":"light","font":"roboto"}"#).unwrap();
        let legacy = ThemeConfig::load_from(&path);
        assert_eq!(legacy.display, DisplayPreset::Auto);

        fs::write(&path, "{rusak").unwrap();
        assert_eq!(ThemeConfig::load_from(&path), ThemeConfig::default());

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn all_material_palettes_pass_wcag_aa_contrast_in_both_modes() {
        for palette in ThemePalette::ALL {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let t = tokens_for(palette, mode);
                let tag = format!("{palette:?}/{mode:?}");

                let text_pairs = [
                    ("on_surface / bg", t.on_surface, t.bg),
                    ("on_surface / low", t.on_surface, t.surface_container_low),
                    ("on_surface / cont", t.on_surface, t.surface_container),
                    ("on_surface / high", t.on_surface, t.surface_container_high),
                    ("on_surface / input", t.on_surface, t.surface_input),
                    ("on_variant / bg", t.on_surface_variant, t.bg),
                    ("on_variant / low", t.on_surface_variant, t.surface_container_low),
                    ("on_variant / cont", t.on_surface_variant, t.surface_container),
                    ("on_variant / high", t.on_surface_variant, t.surface_container_high),
                    ("on_primary / primary", t.on_primary, t.primary),
                    ("on_primary / primary_hover", t.on_primary, t.primary_hover),
                    ("on_pcont / pcont", t.on_primary_container, t.primary_container),
                    ("error / bg", t.error, t.bg),
                    ("error / low", t.error, t.surface_container_low),
                    ("error / cont", t.error, t.surface_container),
                    ("on_emg / emg", t.on_emergency, t.emergency_bg),
                    ("on_emg / emg_hover", t.on_emergency, t.emergency_hover),
                    ("warning / bg", t.warning, t.bg),
                    ("warning / low", t.warning, t.surface_container_low),
                    ("warning / cont", t.warning, t.surface_container),
                    ("on_wcont / wcont", t.on_warning_container, t.warning_container),
                    ("primary_text / bg", t.primary, t.bg),
                    ("primary_text / cont", t.primary, t.surface_container),
                ];

                for (name, fg, bg) in text_pairs {
                    let r = contrast_ratio(fg, bg);
                    assert!(
                        r >= 4.5,
                        "Kontras teks gagal di {tag} ({name}): {r:.2}:1 < 4.5:1"
                    );
                }

                let ui_pairs = [
                    ("outline / bg", t.outline, t.bg),
                    ("outline / cont", t.outline, t.surface_container),
                    ("outline / input", t.outline, t.surface_input),
                    ("focus / bg", t.focus_ring, t.bg),
                    ("focus / cont", t.focus_ring, t.surface_container),
                    ("focus / input", t.focus_ring, t.surface_input),
                    ("emergency / bg", t.emergency_bg, t.bg),
                    ("emergency / high", t.emergency_bg, t.surface_container_high),
                ];

                for (name, a, b) in ui_pairs {
                    let r = contrast_ratio(a, b);
                    assert!(
                        r >= 3.0,
                        "Kontras non-teks gagal di {tag} ({name}): {r:.2}:1 < 3.0:1"
                    );
                }
            }
        }
    }
}
