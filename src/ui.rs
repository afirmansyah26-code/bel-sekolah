//! UI utama Bel Sekolah: shell `Open plane` dengan tema Material Design 3.
//! - Sidebar kiri: identitas, jam langsung, 4 navigasi, kontrol bel manual & darurat, mode cepat.
//! - `Jadwal Bel`: tabel Material 3 header tetap dengan garis pemisah kolom & tombol pil aksi,
//!   plus strip bawah 2 kolom sejajar (`3 Bel Berikutnya` & `Riwayat`).
//! - `Jam Besar`: layar jarak jauh + Mode Fokus.
//! - `Tanggal Khusus`: format tanggal Indonesia (`DD-MM-YYYY`) dengan pratinjau langsung.
//! - `Pengaturan`: 4 kartu Material 2 kolom dengan lebar dan tepi sejajar presisi.

use crate::prayer::{self, PrayerName, PrayerSyncStatus};
use crate::schedule::{
    Alarm, Days, Schedule, SpecialDate, SpecialDateMode, Template, TEMPLATE_PRESETS,
};
use crate::theme::{self, DisplayPreset, PaletteTokens, ThemeFont, ThemeMode, ThemePalette};
use crate::{AppTab, BelApp, PendingDelete};
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, TimeZone, Weekday};
use egui::viewport::ViewportCommand;
use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, Order, Pos2, RichText, Stroke, Vec2};

impl BelApp {
    pub fn draw_main(&mut self, ctx: &egui::Context) {
        let tokens = self.theme.tokens();

        // Navigasi keyboard: Escape menutup modal teratas atau keluar dari Mode Fokus Jam Besar.
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.pending_delete.is_some() {
                self.pending_delete = None;
            } else if self.pin_dialog_open {
                self.pin_dialog_open = false;
            } else if self.editing {
                self.editing = false;
            } else if self.active_tab == AppTab::Dashboard && self.dashboard_focus_mode {
                self.dashboard_focus_mode = false;
            }
        }

        // --- Sidebar kiri (`Open plane` shell) ---
        let show_sidebar = !(self.active_tab == AppTab::Dashboard && self.dashboard_focus_mode);
        if show_sidebar {
            self.draw_sidebar(ctx, &tokens);
        }

        // --- Kanvas utama sesuai halaman aktif ---
        let central_frame = Frame::new()
            .fill(tokens.bg)
            .inner_margin(Margin::symmetric(20, 16));

        egui::CentralPanel::default()
            .frame(central_frame)
            .show(ctx, |ui| match self.active_tab {
                AppTab::Dashboard => self.draw_dashboard_view(ctx, ui, &tokens),
                AppTab::Schedule => self.draw_schedule_view(ui, &tokens),
                AppTab::Prayer => self.draw_prayer_view(ctx, ui, &tokens),
                AppTab::SpecialDates => self.draw_special_dates_view(ui, &tokens),
                AppTab::Settings => self.draw_settings_view(ctx, ui, &tokens),
            });

        // --- Modal Material Design 3 mengambang dengan scrim redup ---
        if self.editing && !self.pin_locked {
            draw_modal_scrim(ctx, &tokens);
            self.draw_editor_dialog(ctx, &tokens);
        }
        if self.pin_dialog_open {
            draw_modal_scrim(ctx, &tokens);
            self.draw_pin_dialog(ctx, &tokens);
        }
        if self.pending_delete.is_some() && !self.pin_locked {
            draw_modal_scrim(ctx, &tokens);
            self.draw_delete_confirm_dialog(ctx, &tokens);
        }

        // --- Popup peringatan (fallback non-Windows; di Windows tampil sebagai popup desktop mandiri) ---
        #[cfg(not(windows))]
        if let Some(text) = self.warning_popup.clone() {
            if self.warning_open {
                let mut close = false;
                egui::Window::new("Peringatan Bel")
                    .collapsible(false)
                    .resizable(false)
                    .open(&mut self.warning_open)
                    .show(ctx, |ui| {
                        ui.label(RichText::new(text).strong());
                        ui.label("Bel utama tetap bunyi di jamnya, walau popup ini ditutup.");
                        if ui.add(theme::filled_button("Tutup", &tokens)).clicked() {
                            close = true;
                        }
                    });
                if close {
                    self.warning_open = false;
                }
            }
        }
    }

    /// Sidebar navigasi kiri (`Open plane`, lebar 206 px, kontrol bawah selalu tampil rapi).
    fn draw_sidebar(&mut self, ctx: &egui::Context, tokens: &PaletteTokens) {
        let now = Local::now();
        let sidebar_frame = Frame::new()
            .fill(tokens.bg)
            .inner_margin(Margin::symmetric(14, 16));

        egui::SidePanel::left("nav_sidebar")
            .frame(sidebar_frame)
            .resizable(false)
            .exact_width(206.0)
            .show_separator_line(true)
            .show(ctx, |ui| {
                let w = ui.available_width();

                // Identitas produk dengan ikon aplikasi Material Design 3
                ui.horizontal(|ui| {
                    if let Some(tex) = &self.app_icon_tex {
                        ui.add(egui::Image::new((tex.id(), Vec2::splat(24.0))));
                    } else {
                        theme::paint_bell_mark(ui, tokens.primary);
                    }
                    ui.label(
                        RichText::new("Bel Sekolah")
                            .size(16.5)
                            .strong()
                            .color(tokens.on_surface),
                    );
                });

                ui.add_space(12.0);

                // Jam langsung & tanggal ringkas
                Frame::new()
                    .fill(tokens.surface_container)
                    .stroke(Stroke::new(1.0_f32, tokens.outline_variant))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(
                            RichText::new(now.format("%H:%M:%S").to_string())
                                .monospace()
                                .strong()
                                .size(20.0)
                                .color(tokens.on_surface),
                        );
                        ui.label(
                            RichText::new(format_tanggal_ringkas_id(&now))
                                .size(11.5)
                                .color(tokens.on_surface_variant),
                        );
                    });

                ui.add_space(10.0);
                ui.label(
                    RichText::new("Navigasi")
                        .size(11.5)
                        .color(tokens.on_surface_variant),
                );
                ui.add_space(4.0);

                let sp_badge = if self.special_dates.entries.is_empty() {
                    None
                } else {
                    Some(self.special_dates.entries.len().to_string())
                };

                if theme::sidebar_nav_item(
                    ui,
                    "Dashboard",
                    None,
                    self.active_tab == AppTab::Dashboard,
                    tokens,
                )
                .clicked()
                {
                    if self.active_tab != AppTab::Dashboard {
                        self.status.clear();
                    }
                    self.active_tab = AppTab::Dashboard;
                    self.editing = false;
                }
                if theme::sidebar_nav_item(
                    ui,
                    "Jadwal Bel",
                    None,
                    self.active_tab == AppTab::Schedule,
                    tokens,
                )
                .clicked()
                {
                    if self.active_tab != AppTab::Schedule {
                        self.status.clear();
                    }
                    self.active_tab = AppTab::Schedule;
                }
                if theme::sidebar_nav_item(
                    ui,
                    "Jadwal Sholat",
                    None,
                    self.active_tab == AppTab::Prayer,
                    tokens,
                )
                .clicked()
                {
                    if self.active_tab != AppTab::Prayer {
                        self.status.clear();
                    }
                    self.active_tab = AppTab::Prayer;
                    self.editing = false;
                    if self.prayer_cities.is_empty() && !self.prayer_cities_loading {
                        self.trigger_prayer_cities_fetch(ctx.clone());
                    }
                }
                if theme::sidebar_nav_item(
                    ui,
                    "Tanggal Khusus",
                    sp_badge.as_deref(),
                    self.active_tab == AppTab::SpecialDates,
                    tokens,
                )
                .clicked()
                {
                    if self.active_tab != AppTab::SpecialDates {
                        self.status.clear();
                    }
                    self.active_tab = AppTab::SpecialDates;
                    self.editing = false;
                    if self.special_date_input.trim().is_empty() {
                        self.special_date_input = Local::now().format("%d-%m-%Y").to_string();
                    }
                }
                if theme::sidebar_nav_item(
                    ui,
                    "Pengaturan",
                    None,
                    self.active_tab == AppTab::Settings,
                    tokens,
                )
                .clicked()
                {
                    if self.active_tab != AppTab::Settings {
                        self.status.clear();
                    }
                    self.active_tab = AppTab::Settings;
                    self.editing = false;
                }

                // Dorong blok kontrol bawah rapi dengan ruang napas lega di tepi bawah sidebar
                let pin_extra = if self.pin_config.is_set() { 40.0 } else { 0.0 };
                let bottom_block_h = 208.0 + pin_extra;
                let spacer = (ui.available_height() - bottom_block_h).max(8.0);
                ui.add_space(spacer);

                if self.pin_config.is_set() {
                    if self.pin_locked {
                        if ui
                            .add_sized(
                                [w, 28.0],
                                theme::warning_button("Buka Kunci (PIN)", tokens),
                            )
                            .clicked()
                        {
                            self.open_pin_dialog(false);
                        }
                    } else if ui
                        .add_sized([w, 28.0], theme::secondary_button("Kunci Pengaturan", tokens))
                        .clicked()
                    {
                        self.pin_locked = true;
                        self.editing = false;
                        self.status = "Pengaturan dikunci dengan PIN.".to_string();
                        self.push_log("Pengaturan dikunci dengan PIN.");
                    }
                    ui.add_space(8.0);
                }

                ui.label(
                    RichText::new("Kontrol Bel")
                        .size(11.5)
                        .color(tokens.on_surface_variant),
                );
                ui.add_space(4.0);

                // Baris Bunyikan + Stop Bel berdampingan presisi
                let half_w = (w - 6.0) / 2.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if ui
                        .add_sized([half_w, 28.0], theme::secondary_button("Bunyikan", tokens))
                        .on_hover_text("Bunyikan bel manual sekarang (beep tes)")
                        .clicked()
                    {
                        self.audio.play_beep(1.0);
                        self.push_log("Bunyi manual (beep tes).");
                    }
                    if ui
                        .add_sized([half_w, 28.0], theme::secondary_button("Stop Bel", tokens))
                        .on_hover_text("Hentikan suara bel yang sedang berbunyi")
                        .clicked()
                    {
                        self.audio.stop();
                        self.push_log("Bel dihentikan manual.");
                    }
                });

                ui.add_space(6.0);

                if ui
                    .add_sized([w, 28.0], theme::secondary_button("Tes Peringatan", tokens))
                    .on_hover_text("Tes tampilan popup peringatan desktop (tanpa suara)")
                    .clicked()
                {
                    let next = self
                        .schedule
                        .next_alarms_with_special(1, &self.special_dates);
                    if let Some((_, name, time)) = next.first() {
                        let mins = self
                            .schedule
                            .alarms
                            .iter()
                            .find(|a| a.name == *name && a.time == *time)
                            .map(|a| a.warning_minutes)
                            .unwrap_or(self.schedule.warning_default_minutes);
                        self.test_warning_popup(name, time, mins);
                    } else {
                        let mins = self.schedule.warning_default_minutes;
                        self.test_warning_popup("Bel Sekolah", "07:30", mins);
                    }
                }

                ui.add_space(6.0);

                if ui
                    .add_sized([w, 30.0], theme::emergency_button("Bel Darurat", tokens))
                    .on_hover_text("Bunyikan sirene bel darurat dua nada")
                    .clicked()
                {
                    self.audio.play_emergency_bell();
                    self.status =
                        "BEL DARURAT dibunyikan! Klik Stop Bel untuk menghentikan.".to_string();
                    self.push_log("BEL DARURAT dibunyikan manual.");
                }

                ui.add_space(8.0);
                theme::paint_hairline(ui, tokens.outline_variant);
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    let toggle_label = match self.theme.mode {
                        ThemeMode::Light => "Mode Gelap",
                        ThemeMode::Dark => "Mode Terang",
                    };
                    if theme::text_action_button(ui, toggle_label, true, false, tokens)
                        .on_hover_text("Ganti cepat mode Terang / Gelap")
                        .clicked()
                    {
                        self.theme.mode = self.theme.mode.toggled();
                        self.theme.apply(ctx);
                        self.theme.save();
                        let msg = format!(
                            "Tema diubah ke {} ({}).",
                            self.theme.palette.label(),
                            self.theme.mode.label()
                        );
                        self.status = msg.clone();
                        self.push_log(&msg);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::text_action_button(ui, "Keluar", true, false, tokens)
                            .on_hover_text("Tutup aplikasi sepenuhnya")
                            .clicked()
                        {
                            self.tray_quit = true;
                        }
                    });
                });
                ui.add_space(6.0);
            });
    }

    /// Halaman utama: `Jadwal Bel` (tabel Material 3 dengan pemisah kolom & tombol pil aksi).
    fn draw_schedule_view(&mut self, ui: &mut egui::Ui, tokens: &PaletteTokens) {
        let locked = self.pin_locked;
        let lock_hint = "Pengaturan terkunci. Klik 'Buka Kunci (PIN)' di panel kiri.";
        let now = Local::now();
        let paused = self.is_paused_today();
        let next_three = self
            .schedule
            .next_alarms_with_special(3, &self.special_dates);
        let today_special = self
            .special_dates
            .find_for_date(now.date_naive())
            .map(|e| e.summary());

        // --- Header halaman ---
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(
                    RichText::new("Jadwal Bel")
                        .size(20.0)
                        .strong()
                        .color(tokens.on_surface),
                );
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if paused {
                        theme::status_chip(
                            ui,
                            "Jeda hari ini aktif",
                            tokens.warning_container,
                            tokens.on_warning_container,
                        );
                        if theme::text_action_button(ui, "Hentikan Jeda", true, false, tokens)
                            .clicked()
                        {
                            self.cancel_pause_today();
                        }
                    } else {
                        if let Some(ref sp) = today_special {
                            theme::status_chip(
                                ui,
                                &format!("Khusus: {sp}"),
                                tokens.warning_container,
                                tokens.on_warning_container,
                            );
                        }
                        if let Some((when, name, time)) = next_three.first() {
                            let secs = (*when - now).num_seconds().max(0);
                            let cd = format_countdown(secs);
                            let cd_color = if secs <= 300 {
                                tokens.warning
                            } else {
                                tokens.primary
                            };
                            ui.label(
                                RichText::new("Berikutnya:")
                                    .size(12.5)
                                    .color(tokens.on_surface_variant),
                            );
                            ui.label(
                                RichText::new(name)
                                    .size(12.5)
                                    .strong()
                                    .color(tokens.on_surface),
                            );
                            ui.label(
                                RichText::new(time)
                                    .monospace()
                                    .strong()
                                    .size(12.5)
                                    .color(cd_color),
                            );
                            ui.label(
                                RichText::new(format!("(dalam {cd})"))
                                    .size(12.5)
                                    .color(tokens.on_surface_variant),
                            );
                        } else {
                            ui.label(
                                RichText::new("Tidak ada jadwal bel aktif berikutnya.")
                                    .size(12.5)
                                    .color(tokens.on_surface_variant),
                            );
                        }
                    }
                });
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add_enabled(
                        !locked,
                        theme::filled_button("+ Tambah Alarm", tokens)
                            .min_size(Vec2::new(0.0, 32.0)),
                    )
                    .on_disabled_hover_text(lock_hint)
                    .clicked()
                {
                    self.start_new();
                }
            });
        });

        ui.add_space(10.0);

        // --- Baris kontrol terpadu: Cari + Template cepat + hitungan aktif ---
        let total_alarms = self.schedule.alarms.len();
        let active_alarms = self.schedule.alarms.iter().filter(|a| a.enabled).count();
        let filtered_alarms: Vec<Alarm> = self
            .schedule
            .alarms
            .iter()
            .filter(|a| alarm_matches_query(a, &self.search_query))
            .cloned()
            .collect();
        let shown_alarms = filtered_alarms.len();

        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.search_query)
                    .hint_text("Cari nama, jam, atau hari...")
                    .desired_width(210.0),
            );
            if !self.search_query.is_empty()
                && ui
                    .add(theme::row_pill_button("Reset", false, false, tokens))
                    .clicked()
            {
                self.search_query.clear();
            }

            ui.add_space(8.0);
            ui.label(
                RichText::new("Template")
                    .size(12.5)
                    .color(tokens.on_surface_variant),
            );
            let selected_name = TEMPLATE_PRESETS
                .get(self.selected_template)
                .map(|&(_, name)| name)
                .unwrap_or("Normal");
            egui::ComboBox::from_id_salt("template_combo")
                .width(126.0)
                .selected_text(selected_name)
                .show_ui(ui, |ui| {
                    for (idx, &(_, name)) in TEMPLATE_PRESETS.iter().enumerate() {
                        ui.selectable_value(&mut self.selected_template, idx, name);
                    }
                });
            if ui
                .add_enabled(!locked, theme::secondary_button("Terapkan", tokens))
                .on_disabled_hover_text(lock_hint)
                .clicked()
            {
                self.apply_selected_template();
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let count_text = if self.search_query.is_empty() {
                    format!("{active_alarms}/{total_alarms} aktif")
                } else {
                    format!("{shown_alarms} dari {total_alarms} alarm")
                };
                ui.label(
                    RichText::new(count_text)
                        .size(12.0)
                        .color(tokens.on_surface_variant),
                );
                if !self.status.is_empty() {
                    let st_color = if is_error_status(&self.status) {
                        tokens.error
                    } else {
                        tokens.on_surface_variant
                    };
                    let short_status = truncate_chars(&self.status, 34);
                    ui.label(RichText::new(short_status).size(12.0).color(st_color))
                        .on_hover_text(&self.status);
                }
            });
        });

        ui.add_space(10.0);

        // --- Banner Peringatan Sistem (jam bentrok / file suara hilang / output audio) ---
        // Tampil langsung di atas tabel agar langsung terlihat tanpa perlu scroll.
        let mut active_warnings: Vec<String> = Vec::new();
        if !self.audio.has_output() {
            active_warnings.push(
                "Tidak ada output audio terdeteksi. Cek speaker atau volume Windows.".to_string(),
            );
        }
        active_warnings.extend(self.system_warnings.iter().cloned());

        if !active_warnings.is_empty() {
            let banner_bg = if tokens.dark_mode {
                Color32::from_rgba_unmultiplied(242, 139, 130, 24)
            } else {
                Color32::from_rgba_unmultiplied(179, 38, 30, 16)
            };
            Frame::new()
                .fill(banner_bg)
                .stroke(Stroke::new(1.0_f32, tokens.error))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        let max_show = 2usize;
                        for (idx, warn) in active_warnings.iter().take(max_show).enumerate() {
                            ui.horizontal(|ui| {
                                if idx == 0 {
                                    theme::status_chip(
                                        ui,
                                        "Peringatan",
                                        tokens.emergency_bg,
                                        tokens.on_emergency,
                                    );
                                }
                                ui.label(
                                    RichText::new(warn)
                                        .size(12.0)
                                        .strong()
                                        .color(tokens.error),
                                );
                            });
                        }
                        if active_warnings.len() > max_show {
                            ui.label(
                                RichText::new(format!(
                                    "+{} peringatan lainnya (lihat panel Riwayat di bawah).",
                                    active_warnings.len() - max_show
                                ))
                                .size(11.5)
                                .color(tokens.on_surface_variant),
                            );
                        }
                    });
                });
            ui.add_space(8.0);
        }

        // --- Kartu Tabel Material 3 (kolom sejajar presisi + pemisah vertikal + tombol pil aksi) ---
        let card_h = 148.0;
        let table_body_max_h = (ui.available_height() - card_h - 54.0).max(165.0);

        let mut to_delete: Option<u32> = None;
        let mut to_edit: Option<u32> = None;
        let mut to_clone: Option<u32> = None;
        let mut to_test: Option<u32> = None;
        let mut toggled: Vec<(u32, bool)> = Vec::new();

        Frame::new()
            .fill(tokens.surface_container_low)
            .stroke(Stroke::new(1.0_f32, tokens.outline_variant))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(0))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let full_w = ui.available_width();
                let scroll_gutter = 10.0;
                let row_w = (full_w - scroll_gutter).max(620.0);

                // Aritmetika lebar kolom eksak (terkunci ke pixel pada header & setiap baris).
                let col_aktif = 46.0;
                let col_jam = 74.0;
                let col_hari = 114.0;
                let col_suara = 128.0;
                let col_ingat = 64.0;
                let col_aksi = 198.0;
                let col_nama = (row_w
                    - col_aktif
                    - col_jam
                    - col_hari
                    - col_suara
                    - col_ingat
                    - col_aksi)
                    .max(110.0);

                // Baris Header Tetap (background tonal lembut + pemisah kolom vertikal 1px)
                let hdr_h = 34.0;
                Frame::new()
                    .fill(tokens.surface_container)
                    .corner_radius(CornerRadius {
                        nw: 10,
                        ne: 10,
                        sw: 0,
                        se: 0,
                    })
                    .inner_margin(Margin::same(0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            let hdr = |ui: &mut egui::Ui, label: &str| {
                                ui.label(
                                    RichText::new(label)
                                        .size(12.0)
                                        .strong()
                                        .color(tokens.on_surface_variant),
                                );
                            };
                            table_cell(ui, col_aktif, hdr_h, Align::Center, true, tokens, |ui| {
                                hdr(ui, "Aktif");
                            });
                            table_cell(ui, col_jam, hdr_h, Align::Max, true, tokens, |ui| {
                                hdr(ui, "Jam");
                            });
                            table_cell(ui, col_hari, hdr_h, Align::Min, true, tokens, |ui| {
                                hdr(ui, "Hari");
                            });
                            table_cell(ui, col_nama, hdr_h, Align::Min, true, tokens, |ui| {
                                hdr(ui, "Nama");
                            });
                            table_cell(ui, col_suara, hdr_h, Align::Min, true, tokens, |ui| {
                                hdr(ui, "Suara");
                            });
                            table_cell(ui, col_ingat, hdr_h, Align::Max, true, tokens, |ui| {
                                hdr(ui, "Ingat");
                            });
                            table_cell(ui, col_aksi, hdr_h, Align::Center, false, tokens, |ui| {
                                hdr(ui, "Aksi");
                            });
                            ui.add_space(scroll_gutter);
                        });
                    });
                theme::paint_hairline(ui, tokens.outline_variant);

                if filtered_alarms.is_empty() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(36.0);
                        if total_alarms == 0 {
                            ui.label(
                                RichText::new("Belum ada jadwal bel tersimpan.")
                                    .strong()
                                    .color(tokens.on_surface),
                            );
                            ui.label(
                                RichText::new(
                                    "Klik '+ Tambah Alarm' atau terapkan template jadwal di atas.",
                                )
                                .size(12.5)
                                .color(tokens.on_surface_variant),
                            );
                            ui.add_space(10.0);
                            if ui
                                .add_enabled(
                                    !locked,
                                    theme::filled_button("+ Tambah Alarm", tokens),
                                )
                                .clicked()
                            {
                                self.start_new();
                            }
                        } else {
                            ui.label(
                                RichText::new(format!(
                                    "Tidak ada alarm yang cocok dengan '{}'.",
                                    self.search_query.trim()
                                ))
                                .strong()
                                .color(tokens.on_surface),
                            );
                            ui.label(
                                RichText::new("Coba kata kunci lain atau bersihkan filter.")
                                    .size(12.5)
                                    .color(tokens.on_surface_variant),
                            );
                            ui.add_space(10.0);
                            if ui
                                .add(theme::secondary_button("Reset Pencarian", tokens))
                                .clicked()
                            {
                                self.search_query.clear();
                            }
                        }
                        ui.add_space(36.0);
                    });
                } else {
                    egui::ScrollArea::vertical()
                        .id_salt("alarms_scroll")
                        .max_height(table_body_max_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            let total_rows = filtered_alarms.len();
                            let row_h = 36.0;

                            for (idx, alarm) in filtered_alarms.iter().enumerate() {
                                let primary_ink = if alarm.enabled {
                                    tokens.on_surface
                                } else {
                                    tokens.on_surface_variant
                                };

                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 0.0;

                                    // 1. Aktif (checkbox kotak membulat)
                                    table_cell(
                                        ui,
                                        col_aktif,
                                        row_h,
                                        Align::Center,
                                        true,
                                        tokens,
                                        |ui| {
                                            let mut enabled = alarm.enabled;
                                            if ui
                                                .add_enabled(
                                                    !locked,
                                                    egui::Checkbox::without_text(&mut enabled),
                                                )
                                                .on_disabled_hover_text(lock_hint)
                                                .changed()
                                            {
                                                toggled.push((alarm.id, enabled));
                                            }
                                        },
                                    );

                                    // 2. Jam (monospace rata kanan, sorot merah jika bentrok)
                                    let is_conflict = self.conflict_alarm_ids.contains(&alarm.id);
                                    table_cell(
                                        ui,
                                        col_jam,
                                        row_h,
                                        Align::Max,
                                        true,
                                        tokens,
                                        |ui| {
                                            let jam_color = if is_conflict {
                                                tokens.error
                                            } else {
                                                primary_ink
                                            };
                                            let jam_text = if is_conflict {
                                                format!("! {}", alarm.time)
                                            } else {
                                                alarm.time.clone()
                                            };
                                            let r = ui.label(
                                                RichText::new(jam_text)
                                                    .monospace()
                                                    .strong()
                                                    .size(13.0)
                                                    .color(jam_color),
                                            );
                                            if is_conflict {
                                                r.on_hover_text(
                                                    "Jadwal bentrok dengan alarm aktif lain di jam & hari yang sama.",
                                                );
                                            }
                                        },
                                    );

                                    // 3. Hari
                                    table_cell(
                                        ui,
                                        col_hari,
                                        row_h,
                                        Align::Min,
                                        true,
                                        tokens,
                                        |ui| {
                                            let lbl = alarm.days.label();
                                            let shown = truncate_chars(&lbl, 15);
                                            let r = ui.label(
                                                RichText::new(shown)
                                                    .size(12.5)
                                                    .color(tokens.on_surface_variant),
                                            );
                                            if lbl.chars().count() > 15 {
                                                r.on_hover_text(lbl);
                                            }
                                        },
                                    );

                                    // 4. Nama (identitas utama)
                                    table_cell(
                                        ui,
                                        col_nama,
                                        row_h,
                                        Align::Min,
                                        true,
                                        tokens,
                                        |ui| {
                                            let max_c =
                                                ((col_nama - 18.0) / 7.2).max(12.0) as usize;
                                            let shown = truncate_chars(&alarm.name, max_c);
                                            let r = ui.label(
                                                RichText::new(shown)
                                                    .size(13.0)
                                                    .color(primary_ink),
                                            );
                                            if alarm.name.chars().count() > max_c {
                                                r.on_hover_text(&alarm.name);
                                            }
                                        },
                                    );

                                    // 5. Suara
                                    table_cell(
                                        ui,
                                        col_suara,
                                        row_h,
                                        Align::Min,
                                        true,
                                        tokens,
                                        |ui| {
                                            if alarm.sound.is_empty() {
                                                ui.label(
                                                    RichText::new("Beep bawaan")
                                                        .size(12.0)
                                                        .color(tokens.on_surface_variant),
                                                );
                                            } else {
                                                let short = short_sound_label(&alarm.sound, 15);
                                                if self.missing_sound_ids.contains(&alarm.id) {
                                                    ui.label(
                                                        RichText::new(format!("{short} (hilang)"))
                                                            .size(12.0)
                                                            .strong()
                                                            .color(tokens.error),
                                                    )
                                                    .on_hover_text(format!(
                                                        "File suara hilang (fallback beep): {}",
                                                        alarm.sound
                                                    ));
                                                } else {
                                                    ui.label(
                                                        RichText::new(short)
                                                            .size(12.0)
                                                            .color(tokens.on_surface_variant),
                                                    )
                                                    .on_hover_text(&alarm.sound);
                                                }
                                            }
                                        },
                                    );

                                    // 6. Ingat (peringatan sebelum bel, rata kanan)
                                    table_cell(
                                        ui,
                                        col_ingat,
                                        row_h,
                                        Align::Max,
                                        true,
                                        tokens,
                                        |ui| {
                                            let warn_str = if alarm.warning_minutes == 0 {
                                                "-".to_string()
                                            } else {
                                                format!("{} mnt", alarm.warning_minutes)
                                            };
                                            ui.label(
                                                RichText::new(warn_str)
                                                    .monospace()
                                                    .size(12.0)
                                                    .color(tokens.on_surface_variant),
                                            );
                                        },
                                    );

                                    // 7. Aksi (tombol pil/chip Material 3 dengan outline rapi)
                                    table_cell(
                                        ui,
                                        col_aksi,
                                        row_h,
                                        Align::Min,
                                        false,
                                        tokens,
                                        |ui| {
                                            ui.spacing_mut().item_spacing.x = 4.0;
                                            ui.spacing_mut().button_padding = Vec2::new(7.0, 2.0);
                                            if ui
                                                .add_enabled(
                                                    !locked,
                                                    theme::row_pill_button(
                                                        "Edit", false, false, tokens,
                                                    ),
                                                )
                                                .clicked()
                                            {
                                                to_edit = Some(alarm.id);
                                            }
                                            if ui
                                                .add_enabled(
                                                    !locked,
                                                    theme::row_pill_button(
                                                        "Clone", false, false, tokens,
                                                    ),
                                                )
                                                .clicked()
                                            {
                                                to_clone = Some(alarm.id);
                                            }
                                            if ui
                                                .add(theme::row_pill_button(
                                                    "Tes", false, true, tokens,
                                                ))
                                                .clicked()
                                            {
                                                to_test = Some(alarm.id);
                                            }
                                            if ui
                                                .add_enabled(
                                                    !locked,
                                                    theme::row_pill_button(
                                                        "Hapus", true, false, tokens,
                                                    ),
                                                )
                                                .clicked()
                                            {
                                                to_delete = Some(alarm.id);
                                            }
                                        },
                                    );
                                });

                                if idx + 1 < total_rows {
                                    theme::paint_hairline(ui, tokens.row_rule);
                                }
                            }
                        });
                }
            });

        // Terapkan mutasi tabel setelah loop
        let had_toggle = !toggled.is_empty();
        for (id, enabled) in toggled {
            if let Some(a) = self.schedule.alarms.iter_mut().find(|a| a.id == id) {
                a.enabled = enabled;
            }
            self.schedule.save();
        }
        if had_toggle {
            self.refresh_system_warnings();
        }
        if let Some(id) = to_edit {
            self.start_edit(id);
        }
        if let Some(id) = to_clone {
            self.clone_alarm(id);
        }
        if let Some(id) = to_delete {
            if let Some(a) = self.schedule.alarms.iter().find(|a| a.id == id) {
                self.pending_delete = Some(PendingDelete::Alarm {
                    id: a.id,
                    name: a.name.clone(),
                    time: a.time.clone(),
                });
            }
        }
        if let Some(id) = to_test {
            if let Some(a) = self.schedule.alarms.iter().find(|a| a.id == id).cloned() {
                if self.audio.play_file(&a.sound, a.volume).is_err() {
                    self.audio.play_beep(a.volume);
                    self.push_log(&format!(
                        "Tes '{}': file suara belum ada, pakai beep.",
                        a.name
                    ));
                }
            }
        }

        ui.add_space(10.0);

        // --- Strip Bawah 2 Kolom Sejajar (seluruh 3 Bel Berikutnya tampil penuh) ---
        ui.columns(2, |cols| {
            theme::tonal_card_frame(tokens, 10).show(&mut cols[0], |ui| {
                ui.set_min_width(ui.available_width());
                ui.set_min_height(card_h - 24.0);
                ui.set_max_height(card_h - 24.0);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("3 Bel Berikutnya")
                            .size(14.0)
                            .strong()
                            .color(tokens.on_surface),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("Jadwal aktif")
                                .size(11.5)
                                .color(tokens.on_surface_variant),
                        );
                    });
                });
                ui.add_space(4.0);

                egui::ScrollArea::vertical()
                    .id_salt("next_three_scroll")
                    .max_height(card_h - 48.0)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        if next_three.is_empty() {
                            ui.label(
                                RichText::new("Tidak ada bel aktif yang terjadwal berikutnya.")
                                    .size(12.0)
                                    .color(tokens.on_surface_variant),
                            );
                        } else {
                            for (when, name, _) in &next_three {
                                ui.horizontal(|ui| {
                                    theme::status_chip(
                                        ui,
                                        &when.format("%H:%M").to_string(),
                                        tokens.primary_container,
                                        tokens.on_primary_container,
                                    );
                                    ui.label(
                                        RichText::new(name)
                                            .size(12.5)
                                            .strong()
                                            .color(tokens.on_surface),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(when.format("%d/%m/%Y").to_string())
                                                .monospace()
                                                .size(11.5)
                                                .color(tokens.on_surface_variant),
                                        );
                                    });
                                });
                            }
                        }
                    });
            });

            theme::card_frame(tokens).show(&mut cols[1], |ui| {
                ui.set_min_width(ui.available_width());
                ui.set_min_height(card_h - 24.0);
                ui.set_max_height(card_h - 24.0);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Riwayat")
                            .size(14.0)
                            .strong()
                            .color(tokens.on_surface),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{} catatan", self.log_lines.len()))
                                .size(11.5)
                                .color(tokens.on_surface_variant),
                        );
                    });
                });
                ui.add_space(4.0);

                if self.log_lines.is_empty() {
                    ui.label(
                        RichText::new("Belum ada aktivitas tercatat pada sesi ini.")
                            .size(12.0)
                            .color(tokens.on_surface_variant),
                    );
                } else {
                    egui::ScrollArea::vertical()
                        .id_salt("history_scroll")
                        .max_height(card_h - 48.0)
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            for line in self.log_lines.iter().rev().take(20) {
                                ui.label(
                                    RichText::new(line)
                                        .size(11.5)
                                        .color(tokens.on_surface_variant),
                                );
                            }
                        });
                }
            });
        });
    }

    /// Halaman 1: `Dashboard` (jam besar, 2 kolom Bel & Jadwal Berikutnya,
    /// dilanjutkan kartu Jadwal Sholat di kiri + Ayat Hari Ini & Informasi di kanan).
    fn draw_dashboard_view(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        tokens: &PaletteTokens,
    ) {
        let now = Local::now();
        let today = now.date_naive();
        let next = self
            .schedule
            .next_alarms_with_special(4, &self.special_dates);
        let paused = self.is_paused_today();
        let today_special = self
            .special_dates
            .find_for_date(today)
            .map(|e| e.summary());

        let active_cache = self
            .prayer_cache
            .as_ref()
            .filter(|c| c.matches_city(&self.prayer_config.city_id))
            .cloned();
        let today_prayer = active_cache.as_ref().and_then(|c| c.for_date(today)).cloned();
        let next_prayer = active_cache.as_ref().and_then(|c| c.next_prayer(now));

        // --- Header atas ---
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Dashboard")
                    .size(16.0)
                    .strong()
                    .color(tokens.on_surface_variant),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let focus_lbl = if self.dashboard_focus_mode {
                    "Tampilkan Menu"
                } else {
                    "Mode Fokus"
                };
                if ui
                    .add(theme::secondary_button(focus_lbl, tokens))
                    .clicked()
                {
                    self.dashboard_focus_mode = !self.dashboard_focus_mode;
                }
                if self.dashboard_focus_mode {
                    if ui
                        .add(theme::emergency_button("Bel Darurat", tokens))
                        .clicked()
                    {
                        self.audio.play_emergency_bell();
                        self.push_log("BEL DARURAT dibunyikan manual.");
                    }
                    if ui.add(theme::secondary_button("Stop Bel", tokens)).clicked() {
                        self.audio.stop();
                        self.push_log("Bel dihentikan manual.");
                    }
                }
            });
        });

        ui.add_space(6.0);

        let mut goto_schedule = false;
        let mut goto_prayer = false;
        let mut cancel_pause = false;
        let mut refresh_verse = false;
        let mut verse_delta: isize = 0;

        // Ukur tinggi viewport sebelum ScrollArea agar layar HD 1360x768 tidak terpotong di bawah.
        let avail_h = ui.available_height();
        let compact_h = avail_h < 700.0 || self.theme.display == DisplayPreset::Hd768;

        egui::ScrollArea::vertical()
            .id_salt("dashboard_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let avail_w = (ui.available_width() - 4.0).max(520.0);
                let wide = avail_w >= 1150.0;
                let spacious = wide
                    && avail_h >= 780.0
                    && self.theme.display != DisplayPreset::Hd768;
                let content_w = avail_w.min(1640.0);
                let side_pad = ((avail_w - content_w) / 2.0).max(0.0);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    if side_pad > 0.0 {
                        ui.add_space(side_pad);
                    }

                    ui.vertical(|ui| {
                        ui.set_min_width(content_w);
                        ui.set_max_width(content_w);

                        // === BLOK JAM BESAR ===
                        let clock_size = if compact_h {
                            if self.dashboard_focus_mode {
                                56.0
                            } else {
                                50.0
                            }
                        } else if spacious {
                            if self.dashboard_focus_mode {
                                92.0
                            } else {
                                80.0
                            }
                        } else if self.dashboard_focus_mode {
                            70.0
                        } else {
                            60.0
                        };
                        let date_size = if compact_h {
                            14.5
                        } else if spacious || self.dashboard_focus_mode {
                            19.5
                        } else {
                            16.5
                        };

                        ui.vertical_centered(|ui| {
                            ui.add_space(if compact_h {
                                0.0
                            } else if spacious || self.dashboard_focus_mode {
                                10.0
                            } else {
                                4.0
                            });
                            ui.label(
                                RichText::new(format_tanggal_id(&now))
                                    .size(date_size)
                                    .color(tokens.on_surface_variant),
                            );
                            ui.add_space(if compact_h { 0.0 } else { 2.0 });
                            ui.label(
                                RichText::new(now.format("%H:%M:%S").to_string())
                                    .monospace()
                                    .strong()
                                    .size(clock_size)
                                    .color(tokens.on_surface),
                            );

                            if paused {
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.add_space((content_w - 260.0).max(0.0) / 2.0);
                                    theme::status_chip(
                                        ui,
                                        "Jeda hari ini aktif",
                                        tokens.warning_container,
                                        tokens.on_warning_container,
                                    );
                                    if ui
                                        .add(theme::warning_button("Hentikan Jeda", tokens))
                                        .clicked()
                                    {
                                        cancel_pause = true;
                                    }
                                });
                            } else if let Some(ref summary) = today_special {
                                ui.add_space(4.0);
                                theme::status_chip(
                                    ui,
                                    &format!("Tanggal Khusus Hari Ini: {summary}"),
                                    tokens.warning_container,
                                    tokens.on_warning_container,
                                );
                            }
                        });

                        ui.add_space(if compact_h {
                            8.0
                        } else if spacious {
                            18.0
                        } else {
                            12.0
                        });

                        // === BARIS 1: 2 KOLOM SEJAJAR (Bel Berikutnya | Jadwal Berikutnya) ===
                        let gap = if compact_h {
                            12.0
                        } else if spacious {
                            18.0
                        } else {
                            14.0
                        };
                        let row_gap = if compact_h {
                            10.0
                        } else if spacious {
                            18.0
                        } else {
                            14.0
                        };
                        let card_pad_x: i8 = if compact_h {
                            14
                        } else if spacious {
                            20
                        } else {
                            16
                        };
                        let card_pad_y: i8 = if compact_h {
                            10
                        } else if spacious {
                            16
                        } else {
                            12
                        };
                        let half_w = (content_w - gap) / 2.0;
                        let row1_inner_w = (half_w - (card_pad_x as f32) * 2.0).max(200.0);
                        let row1_min_h = if compact_h {
                            116.0
                        } else if spacious {
                            176.0
                        } else {
                            144.0
                        };

                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;

                            // --- Kolom 1 Kiri: Kartu Bel Berikutnya ---
                            ui.vertical(|ui| {
                                ui.set_min_width(half_w);
                                ui.set_max_width(half_w);
                                theme::tonal_card_frame(tokens, 14)
                                    .inner_margin(Margin::symmetric(card_pad_x, card_pad_y))
                                    .show(ui, |ui| {
                                        ui.set_min_width(row1_inner_w);
                                        ui.set_max_width(row1_inner_w);
                                        ui.set_min_height(row1_min_h);

                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new("Bel Berikutnya")
                                                    .size(if spacious { 14.0 } else { 12.5 })
                                                    .strong()
                                                    .color(tokens.on_surface_variant),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if paused {
                                                        theme::status_chip(
                                                            ui,
                                                            "Dijeda",
                                                            tokens.warning_container,
                                                            tokens.on_warning_container,
                                                        );
                                                    } else if let Some((when, _, _)) = next.first()
                                                    {
                                                        let day_lbl = if when.date_naive() == today
                                                        {
                                                            "Hari ini"
                                                        } else {
                                                            "Berikutnya"
                                                        };
                                                        theme::status_chip(
                                                            ui,
                                                            day_lbl,
                                                            tokens.primary_container,
                                                            tokens.on_primary_container,
                                                        );
                                                    }
                                                },
                                            );
                                        });

                                        ui.add_space(if compact_h {
                                            6.0
                                        } else if spacious {
                                            14.0
                                        } else {
                                            10.0
                                        });

                                        if paused {
                                            ui.label(
                                                RichText::new(
                                                    "Bel otomatis dijeda sampai besok pagi.",
                                                )
                                                .size(if compact_h {
                                                    15.0
                                                } else if spacious {
                                                    18.0
                                                } else {
                                                    16.0
                                                })
                                                .strong()
                                                .color(tokens.on_surface),
                                            );
                                            ui.add_space(4.0);
                                            ui.label(
                                                RichText::new(
                                                    "Bel manual, Bel Darurat, dan adzan tetap aktif.",
                                                )
                                                .size(if spacious { 13.5 } else { 12.0 })
                                                .color(tokens.on_surface_variant),
                                            );
                                        } else if let Some((when, name, time)) = next.first() {
                                            let secs = (*when - now).num_seconds().max(0);
                                            let countdown = format_countdown(secs);
                                            let cd_color = if secs <= 300 {
                                                tokens.warning
                                            } else {
                                                tokens.primary
                                            };

                                            ui.label(
                                                RichText::new(format!("{name}  |  {time}"))
                                                    .strong()
                                                    .size(if compact_h {
                                                        19.0
                                                    } else if spacious {
                                                        26.0
                                                    } else {
                                                        21.0
                                                    })
                                                    .color(tokens.on_surface),
                                            );
                                            ui.add_space(if compact_h {
                                                3.0
                                            } else if spacious {
                                                8.0
                                            } else {
                                                5.0
                                            });
                                            ui.label(
                                                RichText::new(format!("Dalam {countdown}"))
                                                    .monospace()
                                                    .strong()
                                                    .size(if compact_h {
                                                        21.0
                                                    } else if spacious {
                                                        28.0
                                                    } else {
                                                        22.0
                                                    })
                                                    .color(cd_color),
                                            );
                                            ui.add_space(if compact_h {
                                                3.0
                                            } else if spacious {
                                                8.0
                                            } else {
                                                5.0
                                            });
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} {}",
                                                    format_tanggal_id(when),
                                                    when.format("%H:%M")
                                                ))
                                                .size(if compact_h {
                                                    11.5
                                                } else if spacious {
                                                    13.5
                                                } else {
                                                    12.0
                                                })
                                                .color(tokens.on_surface_variant),
                                            );
                                        } else {
                                            ui.label(
                                                RichText::new("Tidak ada jadwal bel aktif.")
                                                    .size(15.0)
                                                    .color(tokens.on_surface_variant),
                                            );
                                        }
                                    });
                            });

                            ui.add_space(gap);

                            // --- Kolom 1 Kanan: Kartu Jadwal Berikutnya ---
                            ui.vertical(|ui| {
                                ui.set_min_width(half_w);
                                ui.set_max_width(half_w);
                                theme::card_frame(tokens)
                                    .corner_radius(CornerRadius::same(14))
                                    .inner_margin(Margin::symmetric(card_pad_x, card_pad_y))
                                    .show(ui, |ui| {
                                        ui.set_min_width(row1_inner_w);
                                        ui.set_max_width(row1_inner_w);
                                        ui.set_min_height(row1_min_h);

                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new("Jadwal Berikutnya")
                                                    .size(if spacious { 14.0 } else { 12.5 })
                                                    .strong()
                                                    .color(tokens.on_surface_variant),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if ui
                                                        .add(theme::row_pill_button(
                                                            "Kelola", false, false, tokens,
                                                        ))
                                                        .on_hover_text("Buka halaman Jadwal Bel")
                                                        .clicked()
                                                    {
                                                        goto_schedule = true;
                                                    }
                                                },
                                            );
                                        });

                                        ui.add_space(if compact_h {
                                            6.0
                                        } else if spacious {
                                            12.0
                                        } else {
                                            8.0
                                        });

                                        if paused {
                                            ui.label(
                                                RichText::new(
                                                    "Antrean bel dijeda untuk hari ini.",
                                                )
                                                .size(if spacious { 14.0 } else { 13.0 })
                                                .color(tokens.on_surface_variant),
                                            );
                                        } else if next.len() <= 1 {
                                            ui.label(
                                                RichText::new(
                                                    "Tidak ada jadwal bel lanjutan lainnya.",
                                                )
                                                .size(if spacious { 14.0 } else { 13.0 })
                                                .color(tokens.on_surface_variant),
                                            );
                                        } else {
                                            let upcoming: Vec<_> =
                                                next.iter().skip(1).take(3).collect();
                                            let total_u = upcoming.len();
                                            let name_cap = if wide { 42 } else { 26 };
                                            for (idx, (when, name, time)) in
                                                upcoming.into_iter().enumerate()
                                            {
                                                ui.horizontal(|ui| {
                                                    Frame::new()
                                                        .fill(tokens.primary_container)
                                                        .corner_radius(CornerRadius::same(6))
                                                        .inner_margin(Margin::symmetric(
                                                            if compact_h {
                                                                7
                                                            } else if spacious {
                                                                10
                                                            } else {
                                                                8
                                                            },
                                                            if compact_h {
                                                                2
                                                            } else if spacious {
                                                                4
                                                            } else {
                                                                3
                                                            },
                                                        ))
                                                        .show(ui, |ui| {
                                                            ui.label(
                                                                RichText::new(time.as_str())
                                                                    .monospace()
                                                                    .strong()
                                                                    .size(if compact_h {
                                                                        11.5
                                                                    } else if spacious {
                                                                        13.5
                                                                    } else {
                                                                        12.5
                                                                    })
                                                                    .color(
                                                                        tokens
                                                                            .on_primary_container,
                                                                    ),
                                                            );
                                                        });
                                                    ui.add_space(6.0);
                                                    ui.label(
                                                        RichText::new(truncate_chars(
                                                            name, name_cap,
                                                        ))
                                                        .strong()
                                                        .size(if compact_h {
                                                            13.0
                                                        } else if spacious {
                                                            15.0
                                                        } else {
                                                            13.5
                                                        })
                                                        .color(tokens.on_surface),
                                                    );
                                                    ui.with_layout(
                                                        Layout::right_to_left(Align::Center),
                                                        |ui| {
                                                            ui.label(
                                                                RichText::new(
                                                                    when.format("%d/%m/%Y")
                                                                        .to_string(),
                                                                )
                                                                .size(if spacious {
                                                                    12.5
                                                                } else {
                                                                    11.5
                                                                })
                                                                .color(tokens.on_surface_variant),
                                                            );
                                                        },
                                                    );
                                                });
                                                if idx + 1 < total_u {
                                                    let sp = if compact_h {
                                                        3.0
                                                    } else if spacious {
                                                        7.0
                                                    } else {
                                                        5.0
                                                    };
                                                    ui.add_space(sp);
                                                    theme::paint_hairline(ui, tokens.row_rule);
                                                    ui.add_space(sp);
                                                }
                                            }
                                        }
                                    });
                            });
                        });

                        ui.add_space(row_gap);

                        // === BARIS 2: KIRI = Jadwal Sholat, KANAN = Ayat Hari Ini & Informasi ===
                        let left_w = ((content_w - gap) * 0.45).clamp(290.0, 680.0);
                        let right_w = (content_w - gap - left_w).max(260.0);
                        let left_inner_w = (left_w - (card_pad_x as f32) * 2.0).max(230.0);
                        let right_inner_w = (right_w - (card_pad_x as f32) * 2.0).max(220.0);
                        let prayer_row_h = if compact_h {
                            31.0
                        } else if spacious {
                            44.0
                        } else {
                            36.0
                        };

                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;

                            // --- Kolom 2 Kiri: Kartu Jadwal Sholat ---
                            ui.vertical(|ui| {
                                ui.set_min_width(left_w);
                                ui.set_max_width(left_w);

                                theme::card_frame(tokens)
                                    .corner_radius(CornerRadius::same(14))
                                    .inner_margin(Margin::symmetric(card_pad_x, card_pad_y))
                                    .show(ui, |ui| {
                                        ui.set_min_width(left_inner_w);
                                        ui.set_max_width(left_inner_w);
                                        ui.set_min_height(if compact_h {
                                            232.0
                                        } else if spacious {
                                            318.0
                                        } else {
                                            268.0
                                        });

                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new("Jadwal Sholat")
                                                    .size(if compact_h {
                                                        14.0
                                                    } else if spacious {
                                                        16.0
                                                    } else {
                                                        14.5
                                                    })
                                                    .strong()
                                                    .color(tokens.on_surface),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    theme::status_chip(
                                                        ui,
                                                        &self.prayer_config.city_name,
                                                        tokens.surface_container_high,
                                                        tokens.on_surface,
                                                    );
                                                },
                                            );
                                        });

                                        ui.add_space(if compact_h {
                                            6.0
                                        } else if spacious {
                                            12.0
                                        } else {
                                            10.0
                                        });

                                        if let Some(ref tp) = today_prayer {
                                            let w_col_name = (left_inner_w * 0.36).max(86.0);
                                            let w_col_time = (left_inner_w * 0.24).max(66.0);
                                            let w_col_status =
                                                (left_inner_w - w_col_name - w_col_time).max(84.0);

                                            // Header kolom bergaya papan jadwal sholat rapi
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 0.0;
                                                table_cell(
                                                    ui,
                                                    w_col_name,
                                                    22.0,
                                                    Align::Min,
                                                    false,
                                                    tokens,
                                                    |ui| {
                                                        ui.label(
                                                            RichText::new("SHOLAT")
                                                                .size(if wide {
                                                                    11.5
                                                                } else {
                                                                    10.5
                                                                })
                                                                .strong()
                                                                .color(tokens.on_surface_variant),
                                                        );
                                                    },
                                                );
                                                table_cell(
                                                    ui,
                                                    w_col_time,
                                                    22.0,
                                                    Align::Center,
                                                    false,
                                                    tokens,
                                                    |ui| {
                                                        ui.label(
                                                            RichText::new("ADZAN")
                                                                .size(if wide {
                                                                    11.5
                                                                } else {
                                                                    10.5
                                                                })
                                                                .strong()
                                                                .color(tokens.on_surface_variant),
                                                        );
                                                    },
                                                );
                                                table_cell(
                                                    ui,
                                                    w_col_status,
                                                    22.0,
                                                    Align::Max,
                                                    false,
                                                    tokens,
                                                    |ui| {
                                                        ui.label(
                                                            RichText::new("STATUS")
                                                                .size(if wide {
                                                                    11.5
                                                                } else {
                                                                    10.5
                                                                })
                                                                .strong()
                                                                .color(tokens.on_surface_variant),
                                                        );
                                                    },
                                                );
                                            });
                                            ui.add_space(4.0);

                                            for (idx, pname) in
                                                PrayerName::ALL.into_iter().enumerate()
                                            {
                                                let time_str = tp.time_for(pname);
                                                let p_dt = tp.parsed_time_for(pname).and_then(|t| {
                                                    Local
                                                        .from_local_datetime(&today.and_time(t))
                                                        .single()
                                                });
                                                let is_next = next_prayer.as_ref().is_some_and(
                                                    |np| {
                                                        np.when.date_naive() == today
                                                            && np.name == pname
                                                    },
                                                );
                                                let is_past =
                                                    !is_next && p_dt.is_some_and(|dt| dt <= now);

                                                let row_fill = if is_next {
                                                    tokens.primary_container
                                                } else {
                                                    Color32::TRANSPARENT
                                                };
                                                let row_stroke = if is_next {
                                                    Stroke::new(1.0_f32, tokens.primary)
                                                } else {
                                                    Stroke::NONE
                                                };
                                                let name_fg = if is_next {
                                                    tokens.on_primary_container
                                                } else if is_past {
                                                    tokens.outline
                                                } else {
                                                    tokens.on_surface
                                                };
                                                let time_fg = if is_next {
                                                    tokens.primary
                                                } else if is_past {
                                                    tokens.outline
                                                } else {
                                                    tokens.on_surface
                                                };

                                                let status_text = if is_next {
                                                    if let Some(ref np) = next_prayer {
                                                        let s =
                                                            (np.when - now).num_seconds().max(0);
                                                        format!("Dalam {}", format_countdown(s))
                                                    } else {
                                                        "Berikutnya".to_string()
                                                    }
                                                } else if is_past {
                                                    "Selesai".to_string()
                                                } else if self.prayer_config.adzan_enabled
                                                    && self
                                                        .prayer_config
                                                        .per_prayer
                                                        .is_enabled(pname)
                                                {
                                                    "Adzan".to_string()
                                                } else {
                                                    "Nonaktif".to_string()
                                                };
                                                let status_fg = if is_next {
                                                    tokens.on_primary_container
                                                } else if is_past {
                                                    tokens.outline
                                                } else {
                                                    tokens.on_surface_variant
                                                };

                                                Frame::new()
                                                    .fill(row_fill)
                                                    .stroke(row_stroke)
                                                    .corner_radius(CornerRadius::same(10))
                                                    .show(ui, |ui| {
                                                        ui.horizontal(|ui| {
                                                            ui.spacing_mut().item_spacing.x = 0.0;
                                                            table_cell(
                                                                ui,
                                                                w_col_name,
                                                                prayer_row_h,
                                                                Align::Min,
                                                                false,
                                                                tokens,
                                                                |ui| {
                                                                    ui.label(
                                                                        RichText::new(
                                                                            pname
                                                                                .label()
                                                                                .to_uppercase(),
                                                                        )
                                                                        .size(if compact_h {
                                                                            12.5
                                                                        } else if spacious {
                                                                            14.5
                                                                        } else {
                                                                            13.0
                                                                        })
                                                                        .strong()
                                                                        .color(name_fg),
                                                                    );
                                                                },
                                                            );
                                                            table_cell(
                                                                ui,
                                                                w_col_time,
                                                                prayer_row_h,
                                                                Align::Center,
                                                                false,
                                                                tokens,
                                                                |ui| {
                                                                    let t_sz = if compact_h {
                                                                        if is_next {
                                                                            15.0
                                                                        } else {
                                                                            13.5
                                                                        }
                                                                    } else if spacious {
                                                                        if is_next {
                                                                            18.0
                                                                        } else {
                                                                            16.0
                                                                        }
                                                                    } else if is_next {
                                                                        16.0
                                                                    } else {
                                                                        14.5
                                                                    };
                                                                    ui.label(
                                                                        RichText::new(time_str)
                                                                            .monospace()
                                                                            .strong()
                                                                            .size(t_sz)
                                                                            .color(time_fg),
                                                                    );
                                                                },
                                                            );
                                                            table_cell(
                                                                ui,
                                                                w_col_status,
                                                                prayer_row_h,
                                                                Align::Max,
                                                                false,
                                                                tokens,
                                                                |ui| {
                                                                    let mut rt =
                                                                        RichText::new(&status_text)
                                                                            .size(if compact_h {
                                                                                11.5
                                                                            } else if spacious {
                                                                                13.0
                                                                            } else if is_next {
                                                                                12.0
                                                                            } else {
                                                                                11.5
                                                                            })
                                                                            .color(status_fg);
                                                                    if is_next {
                                                                        rt = rt.monospace().strong();
                                                                    }
                                                                    ui.label(rt);
                                                                },
                                                            );
                                                        });
                                                    });

                                                if idx < 4 && !is_next {
                                                    theme::paint_hairline(ui, tokens.row_rule);
                                                }
                                            }

                                            ui.add_space(if compact_h { 6.0 } else { 10.0 });
                                            theme::paint_hairline(ui, tokens.outline_variant);
                                            ui.add_space(if compact_h { 5.0 } else { 8.0 });
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "Imsak {}  •  Terbit {}  •  Dhuha {}",
                                                        tp.imsak, tp.terbit, tp.dhuha
                                                    ))
                                                    .size(if spacious { 12.5 } else { 11.5 })
                                                    .color(tokens.on_surface_variant),
                                                );
                                            });
                                        } else {
                                            ui.add_space(16.0);
                                            ui.label(
                                                RichText::new(if self.is_prayer_fetching() {
                                                    "Sedang memuat jadwal sholat..."
                                                } else {
                                                    "Jadwal sholat hari ini belum tersedia."
                                                })
                                                .size(13.0)
                                                .color(tokens.on_surface_variant),
                                            );
                                            ui.add_space(10.0);
                                            if ui
                                                .add(theme::tonal_button(
                                                    "Buka Jadwal Sholat",
                                                    tokens,
                                                ))
                                                .clicked()
                                            {
                                                goto_prayer = true;
                                            }
                                        }
                                    });
                            });

                            ui.add_space(gap);

                            // --- Kolom 2 Kanan: Ayat Hari Ini + Informasi Hari Ini ---
                            ui.vertical(|ui| {
                                ui.set_min_width(right_w);
                                ui.set_max_width(right_w);

                                // Kartu 2A: Ayat Hari Ini (online MyQuran /v2/quran/ayat/acak + cache harian + fallback offline)
                                let online_verse = self.daily_verse.clone();
                                let fallback_verse =
                                    prayer::daily_verse_for(today, self.dashboard_verse_offset);
                                let verse_ref = online_verse
                                    .as_ref()
                                    .map(|v| v.reference.as_str())
                                    .unwrap_or(fallback_verse.reference);
                                let verse_text = online_verse
                                    .as_ref()
                                    .map(|v| v.text.as_str())
                                    .unwrap_or(fallback_verse.text);
                                #[cfg(windows)]
                                let verse_arab = online_verse
                                    .as_ref()
                                    .map(|v| v.arab.as_str())
                                    .unwrap_or("");
                                let verse_latin = online_verse
                                    .as_ref()
                                    .map(|v| prayer::sanitize_latin_for_ui(&v.latin))
                                    .unwrap_or_default();
                                let verse_footer = if let Some(ref ov) = online_verse {
                                    if self.daily_verse_offline || !ov.is_for_date(today) {
                                        format!(
                                            "Sumber: {} (cache offline {})",
                                            ov.source, ov.date
                                        )
                                    } else {
                                        format!(
                                            "Sumber: {}  •  Diacak otomatis tiap hari",
                                            ov.source
                                        )
                                    }
                                } else if self.daily_verse_fetching {
                                    "Memuat ayat dari MyQuran API v2...".to_string()
                                } else {
                                    format!(
                                        "Mode offline (ayat lokal)  •  Tema: {}",
                                        fallback_verse.topic
                                    )
                                };

                                theme::tonal_card_frame(tokens, 14)
                                    .inner_margin(Margin::symmetric(card_pad_x, card_pad_y))
                                    .show(ui, |ui| {
                                        ui.set_min_width(right_inner_w);
                                        ui.set_max_width(right_inner_w);

                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new("Ayat Hari Ini")
                                                    .size(if compact_h {
                                                        14.0
                                                    } else if spacious {
                                                        16.0
                                                    } else {
                                                        14.5
                                                    })
                                                    .strong()
                                                    .color(tokens.on_surface),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    let btn_lbl = if self.daily_verse_fetching {
                                                        "Memuat..."
                                                    } else {
                                                        "Acak"
                                                    };
                                                    if ui
                                                        .add_enabled(
                                                            !self.daily_verse_fetching,
                                                            theme::row_pill_button(
                                                                btn_lbl, false, false, tokens,
                                                            ),
                                                        )
                                                        .on_hover_text(
                                                            "Ambil ayat acak baru dari MyQuran API v2",
                                                        )
                                                        .clicked()
                                                    {
                                                        refresh_verse = true;
                                                    }
                                                    if online_verse.is_none() {
                                                        if ui
                                                            .add(theme::row_pill_button(
                                                                ">", false, false, tokens,
                                                            ))
                                                            .on_hover_text("Ayat offline berikutnya")
                                                            .clicked()
                                                        {
                                                            verse_delta = 1;
                                                        }
                                                        if ui
                                                            .add(theme::row_pill_button(
                                                                "<", false, false, tokens,
                                                            ))
                                                            .on_hover_text("Ayat offline sebelumnya")
                                                            .clicked()
                                                        {
                                                            verse_delta = -1;
                                                        }
                                                    }
                                                    ui.add_space(4.0);
                                                    theme::status_chip(
                                                        ui,
                                                        verse_ref,
                                                        tokens.primary_container,
                                                        tokens.on_primary_container,
                                                    );
                                                },
                                            );
                                        });

                                        ui.add_space(if compact_h {
                                            6.0
                                        } else if spacious {
                                            12.0
                                        } else {
                                            10.0
                                        });

                                        // Blok kutipan dengan garis aksen vertikal kiri 3 px
                                        let quote_max_w = (right_inner_w - 18.0).max(180.0);
                                        #[cfg(windows)]
                                        let arab_tex_info: Option<(egui::TextureId, Vec2)> =
                                            if !verse_arab.trim().is_empty() {
                                                let ppp = ctx.pixels_per_point().max(1.0);
                                                let q_logical =
                                                    ((quote_max_w / 16.0).floor() * 16.0).max(176.0);
                                                let w_px = (q_logical * ppp).round() as u32;
                                                let arab_pt = if compact_h {
                                                    23.0
                                                } else if spacious {
                                                    31.0
                                                } else {
                                                    25.0
                                                };
                                                let font_px = (arab_pt * ppp).round() as i32;
                                                let fg = [
                                                    tokens.on_surface.r(),
                                                    tokens.on_surface.g(),
                                                    tokens.on_surface.b(),
                                                ];
                                                let bg = [
                                                    tokens.surface_container.r(),
                                                    tokens.surface_container.g(),
                                                    tokens.surface_container.b(),
                                                ];
                                                let needs_render = match &self.arabic_verse_tex {
                                                    Some((t, w, f, c1, c2, _)) => {
                                                        t != verse_arab
                                                            || *w != w_px
                                                            || *f != font_px
                                                            || *c1 != fg
                                                            || *c2 != bg
                                                    }
                                                    None => true,
                                                };
                                                if needs_render {
                                                    if let Some((rw, rh, rgba)) =
                                                        crate::win32::render_arabic_rgba(
                                                            verse_arab,
                                                            w_px,
                                                            font_px,
                                                            (fg[0], fg[1], fg[2]),
                                                            (bg[0], bg[1], bg[2]),
                                                        )
                                                    {
                                                        let img =
                                                            egui::ColorImage::from_rgba_unmultiplied(
                                                                [rw, rh],
                                                                &rgba,
                                                            );
                                                        let tex = ctx.load_texture(
                                                            "daily_verse_arab",
                                                            img,
                                                            egui::TextureOptions::LINEAR,
                                                        );
                                                        self.arabic_verse_tex = Some((
                                                            verse_arab.to_string(),
                                                            w_px,
                                                            font_px,
                                                            fg,
                                                            bg,
                                                            tex,
                                                        ));
                                                    }
                                                }
                                                self.arabic_verse_tex.as_ref().map(|(_, _, _, _, _, tex)| {
                                                    let sz = tex.size();
                                                    (
                                                        tex.id(),
                                                        Vec2::new(
                                                            sz[0] as f32 / ppp,
                                                            sz[1] as f32 / ppp,
                                                        ),
                                                    )
                                                })
                                            } else {
                                                None
                                            };

                                        let quote_resp = ui.horizontal_top(|ui| {
                                            ui.add_space(14.0);
                                            ui.vertical(|ui| {
                                                ui.set_max_width(quote_max_w);
                                                #[cfg(windows)]
                                                if let Some((tid, size)) = arab_tex_info {
                                                    ui.add(egui::Image::new((tid, size)));
                                                    ui.add_space(if compact_h { 3.0 } else { 6.0 });
                                                }
                                                if !verse_latin.is_empty() {
                                                    ui.label(
                                                        RichText::new(&verse_latin)
                                                            .italics()
                                                            .size(if compact_h {
                                                                11.5
                                                            } else if spacious {
                                                                13.0
                                                            } else {
                                                                12.0
                                                            })
                                                            .color(tokens.on_surface_variant),
                                                    );
                                                    ui.add_space(if compact_h { 3.0 } else { 5.0 });
                                                }
                                                ui.label(
                                                    RichText::new(verse_text)
                                                        .size(if compact_h {
                                                            12.5
                                                        } else if spacious {
                                                            15.0
                                                        } else {
                                                            13.5
                                                        })
                                                        .color(tokens.on_surface),
                                                );
                                                ui.add_space(if compact_h { 4.0 } else { 8.0 });
                                                ui.label(
                                                    RichText::new(&verse_footer)
                                                        .size(if compact_h {
                                                            11.0
                                                        } else if spacious {
                                                            12.0
                                                        } else {
                                                            11.5
                                                        })
                                                        .color(tokens.on_surface_variant),
                                                );
                                            });
                                        });
                                        let qrect = quote_resp.response.rect;
                                        ui.painter().rect_filled(
                                            egui::Rect::from_min_max(
                                                Pos2::new(qrect.left(), qrect.top() + 2.0),
                                                Pos2::new(
                                                    qrect.left() + 3.0,
                                                    qrect.bottom() - 2.0,
                                                ),
                                            ),
                                            CornerRadius::same(2),
                                            tokens.primary,
                                        );
                                    });

                                ui.add_space(row_gap);

                                // Kartu 2B: Informasi Lainnya (Ringkasan Sistem & Aktivitas)
                                let has_alert =
                                    !self.audio.has_output() || !self.system_warnings.is_empty();
                                let enabled_alarms =
                                    self.schedule.alarms.iter().filter(|a| a.enabled).count();
                                let total_alarms = self.schedule.alarms.len();
                                let adzan_active_count = PrayerName::ALL
                                    .into_iter()
                                    .filter(|&p| self.prayer_config.per_prayer.is_enabled(p))
                                    .count();

                                theme::card_frame(tokens)
                                    .corner_radius(CornerRadius::same(14))
                                    .inner_margin(Margin::symmetric(card_pad_x, card_pad_y))
                                    .show(ui, |ui| {
                                        ui.set_min_width(right_inner_w);
                                        ui.set_max_width(right_inner_w);

                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new("Informasi Hari Ini")
                                                    .size(if compact_h {
                                                        13.5
                                                    } else if spacious {
                                                        15.5
                                                    } else {
                                                        14.0
                                                    })
                                                    .strong()
                                                    .color(tokens.on_surface),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if has_alert {
                                                        theme::status_chip(
                                                            ui,
                                                            "Perlu Perhatian",
                                                            tokens.warning_container,
                                                            tokens.on_warning_container,
                                                        );
                                                    } else {
                                                        theme::status_chip(
                                                            ui,
                                                            "Sistem Normal",
                                                            tokens.primary_container,
                                                            tokens.on_primary_container,
                                                        );
                                                    }
                                                },
                                            );
                                        });

                                        ui.add_space(if compact_h { 4.0 } else { 10.0 });

                                        let info_val_size = if compact_h {
                                            11.5
                                        } else if spacious {
                                            13.0
                                        } else {
                                            12.0
                                        };
                                        let info_row_pad = if compact_h { 2.5 } else { 5.0 };
                                        let log_cap = if wide { 88 } else { 52 };

                                        // Baris info 1: Bel Sekolah
                                        let bell_info = if paused {
                                            "Dijeda sampai besok pagi".to_string()
                                        } else if let Some(ref sp) = today_special {
                                            format!("{enabled_alarms}/{total_alarms} aktif  |  Khusus: {sp}")
                                        } else {
                                            format!("{enabled_alarms}/{total_alarms} alarm aktif (jadwal rutin)")
                                        };
                                        dashboard_info_row(
                                            ui,
                                            "Bel Sekolah",
                                            &bell_info,
                                            tokens.on_surface,
                                            info_val_size,
                                            info_row_pad,
                                            tokens,
                                        );
                                        theme::paint_hairline(ui, tokens.row_rule);

                                        // Baris info 2: Alarm Adzan & sumber jadwal
                                        let adzan_info = if !self.prayer_config.adzan_enabled {
                                            format!(
                                                "Nonaktif  |  {}",
                                                self.prayer_config.city_name
                                            )
                                        } else {
                                            let sync_note = match &self.prayer_sync_status {
                                                PrayerSyncStatus::OfflineCache { .. } => {
                                                    " (Offline - cache)"
                                                }
                                                PrayerSyncStatus::Error(_) => " (Belum dimuat)",
                                                _ => "",
                                            };
                                            format!(
                                                "Aktif ({adzan_active_count}/5 waktu)  |  {}{sync_note}",
                                                self.prayer_config.city_name
                                            )
                                        };
                                        dashboard_info_row(
                                            ui,
                                            "Alarm Adzan",
                                            &adzan_info,
                                            tokens.on_surface,
                                            info_val_size,
                                            info_row_pad,
                                            tokens,
                                        );
                                        theme::paint_hairline(ui, tokens.row_rule);

                                        // Baris info 3: Speaker & peringatan sistem
                                        if !self.audio.has_output() {
                                            dashboard_info_row(
                                                ui,
                                                "Audio",
                                                "Output speaker tidak terdeteksi!",
                                                tokens.error,
                                                info_val_size,
                                                info_row_pad,
                                                tokens,
                                            );
                                        } else if let Some(first_warn) =
                                            self.system_warnings.first()
                                        {
                                            let extra = if self.system_warnings.len() > 1 {
                                                format!(" (+{} lainnya)", self.system_warnings.len() - 1)
                                            } else {
                                                String::new()
                                            };
                                            dashboard_info_row(
                                                ui,
                                                "Peringatan",
                                                &format!(
                                                    "{}{extra}",
                                                    truncate_chars(first_warn, log_cap)
                                                ),
                                                tokens.error,
                                                info_val_size,
                                                info_row_pad,
                                                tokens,
                                            );
                                        } else {
                                            dashboard_info_row(
                                                ui,
                                                "Audio & Sistem",
                                                "Speaker siap, tidak ada bentrok jadwal",
                                                tokens.on_surface,
                                                info_val_size,
                                                info_row_pad,
                                                tokens,
                                            );
                                        }

                                        // Baris info 4: Catatan aktivitas terakhir
                                        if let Some(last_log) = self.log_lines.last() {
                                            theme::paint_hairline(ui, tokens.row_rule);
                                            dashboard_info_row(
                                                ui,
                                                "Terakhir",
                                                &truncate_chars(last_log, log_cap),
                                                tokens.on_surface_variant,
                                                info_val_size,
                                                info_row_pad,
                                                tokens,
                                            );
                                        }
                                    });
                            });
                        });
                    });
                });
            });

        if cancel_pause {
            self.cancel_pause_today();
        }
        if refresh_verse {
            self.trigger_daily_verse_fetch(ctx.clone());
        }
        if verse_delta != 0 {
            self.dashboard_verse_offset = self.dashboard_verse_offset.saturating_add(verse_delta);
        }
        if goto_schedule {
            self.active_tab = AppTab::Schedule;
        }
        if goto_prayer {
            self.active_tab = AppTab::Prayer;
            if self.prayer_cities.is_empty() && !self.prayer_cities_loading {
                self.trigger_prayer_cities_fetch(ctx.clone());
            }
        }
    }

    /// Halaman 2: `Jadwal Sholat` (8 waktu hari ini, hitung mundur, pemilih kota & pengaturan adzan).
    fn draw_prayer_view(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        tokens: &PaletteTokens,
    ) {
        let now = Local::now();
        let today = now.date_naive();
        let locked = self.pin_locked;
        let lock_hint = "Pengaturan terkunci. Buka kunci dengan PIN di panel kiri.";
        let fetching = self.is_prayer_fetching();

        let active_cache = self
            .prayer_cache
            .as_ref()
            .filter(|c| c.matches_city(&self.prayer_config.city_id))
            .cloned();
        let today_times = active_cache.as_ref().and_then(|c| c.for_date(today)).cloned();
        let next_prayer = active_cache.as_ref().and_then(|c| c.next_prayer(now));
        let next_today_name = next_prayer
            .as_ref()
            .filter(|np| np.when.date_naive() == today)
            .map(|np| np.name);

        // --- Header halaman ---
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Jadwal Sholat")
                        .size(20.0)
                        .strong()
                        .color(tokens.on_surface),
                );
                let region_suffix = active_cache
                    .as_ref()
                    .filter(|c| !c.region.is_empty())
                    .map(|c| format!(" ({})", c.region))
                    .unwrap_or_default();
                ui.label(
                    RichText::new(format!(
                        "{}{}  |  {}",
                        self.prayer_config.city_name,
                        region_suffix,
                        format_tanggal_id(&now)
                    ))
                    .size(13.0)
                    .color(tokens.on_surface_variant),
                );
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let refresh_lbl = if fetching {
                    "Memuat jadwal..."
                } else {
                    "Perbarui Jadwal"
                };
                if ui
                    .add_enabled(
                        !fetching,
                        theme::filled_button(refresh_lbl, tokens).min_size(Vec2::new(124.0, 32.0)),
                    )
                    .on_hover_text("Ambil ulang jadwal sholat bulan ini dari MyQuran / Kemenag SIHAT")
                    .clicked()
                {
                    self.trigger_prayer_fetch(ctx.clone());
                    if self.prayer_cities.is_empty() && !self.prayer_cities_loading {
                        self.trigger_prayer_cities_fetch(ctx.clone());
                    }
                }
            });
        });

        ui.add_space(10.0);

        // --- Status sumber data / offline / error ---
        match &self.prayer_sync_status {
            PrayerSyncStatus::OfflineCache { fetched_at, .. } => {
                Frame::new()
                    .fill(tokens.warning_container)
                    .stroke(Stroke::new(1.0_f32, tokens.warning))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "Offline — memakai jadwal tersimpan ({fetched_at})."
                                ))
                                .strong()
                                .size(12.5)
                                .color(tokens.on_warning_container),
                            );
                            if let Some(ref c) = active_cache {
                                ui.label(
                                    RichText::new(format!(
                                        "Sumber cache: {} ({} hari). Bel sekolah tetap berjalan normal.",
                                        c.source,
                                        c.days.len()
                                    ))
                                    .size(12.0)
                                    .color(tokens.on_warning_container),
                                );
                            }
                        });
                    });
                ui.add_space(10.0);
            }
            PrayerSyncStatus::Error(err) => {
                let err_bg = if tokens.dark_mode {
                    Color32::from_rgba_unmultiplied(242, 139, 130, 26)
                } else {
                    Color32::from_rgba_unmultiplied(179, 38, 30, 18)
                };
                Frame::new()
                    .fill(err_bg)
                    .stroke(Stroke::new(1.0_f32, tokens.error))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(
                            RichText::new("Jadwal sholat belum dapat dimuat (tidak ada cache lokal).")
                                .strong()
                                .size(12.5)
                                .color(tokens.error),
                        );
                        ui.label(
                            RichText::new(format!(
                                "Detail: {err}. Bel sekolah tetap berjalan normal; periksa internet lalu klik Perbarui Jadwal."
                            ))
                            .size(12.0)
                            .color(tokens.on_surface),
                        );
                    });
                ui.add_space(10.0);
            }
            PrayerSyncStatus::Fetching => {
                ui.horizontal(|ui| {
                    theme::status_chip(
                        ui,
                        "Mengunduh jadwal sholat...",
                        tokens.primary_container,
                        tokens.on_primary_container,
                    );
                    if let Some(ref c) = active_cache {
                        ui.label(
                            RichText::new(format!(
                                "Menampilkan cache {} ({})",
                                c.source, c.fetched_at
                            ))
                            .size(12.0)
                            .color(tokens.on_surface_variant),
                        );
                    }
                });
                ui.add_space(8.0);
            }
            PrayerSyncStatus::Online | PrayerSyncStatus::Idle => {
                if let Some(ref c) = active_cache {
                    ui.horizontal_wrapped(|ui| {
                        theme::status_chip(
                            ui,
                            &c.source,
                            tokens.surface_container_high,
                            tokens.on_surface,
                        );
                        ui.label(
                            RichText::new(format!(
                                "Diperbarui: {}  |  Periode: {:02}/{} ({} hari)",
                                c.fetched_at,
                                c.month,
                                c.year,
                                c.days.len()
                            ))
                            .size(12.0)
                            .color(tokens.on_surface_variant),
                        );
                    });
                    if !self.status.is_empty() {
                        ui.add_space(3.0);
                        let col = if is_error_status(&self.status) {
                            tokens.error
                        } else {
                            tokens.primary
                        };
                        ui.label(RichText::new(&self.status).size(12.0).color(col));
                    }
                    ui.add_space(8.0);
                }
            }
        }

        // --- Konten utama bergulir (ID ScrollArea unik) ---
        egui::ScrollArea::vertical()
            .id_salt("prayer_page_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let total_w = (ui.available_width() - 6.0).max(520.0);

                // --- Strip Hero: Sholat Berikutnya + Hitung Mundur ---
                theme::tonal_card_frame(tokens, 12)
                    .inner_margin(Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.set_min_width((total_w - 32.0).max(480.0));
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("Sholat Berikutnya")
                                        .size(11.5)
                                        .color(tokens.on_surface_variant),
                                );
                                if let Some(ref np) = next_prayer {
                                    let day_tag = if np.when.date_naive() > today {
                                        " (Besok)"
                                    } else {
                                        ""
                                    };
                                    ui.label(
                                        RichText::new(format!(
                                            "{}  {}{}",
                                            np.name.label(),
                                            np.time_str,
                                            day_tag
                                        ))
                                        .strong()
                                        .size(21.0)
                                        .color(tokens.primary),
                                    );
                                } else {
                                    ui.label(
                                        RichText::new("Belum ada data jadwal")
                                            .size(16.0)
                                            .color(tokens.on_surface_variant),
                                    );
                                }
                            });

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if let Some(ref np) = next_prayer {
                                    let secs = (np.when - now).num_seconds().max(0);
                                    let cd = format_countdown(secs);
                                    let cd_color = if secs <= 300 {
                                        tokens.warning
                                    } else {
                                        tokens.on_surface
                                    };
                                    let adzan_on_for_next = self.prayer_config.adzan_enabled
                                        && self.prayer_config.per_prayer.is_enabled(np.name);
                                    let (chip_lbl, chip_bg, chip_fg) = if adzan_on_for_next {
                                        (
                                            "Adzan Aktif",
                                            tokens.primary_container,
                                            tokens.on_primary_container,
                                        )
                                    } else {
                                        (
                                            "Adzan Nonaktif",
                                            tokens.surface_container_high,
                                            tokens.on_surface_variant,
                                        )
                                    };
                                    theme::status_chip(ui, chip_lbl, chip_bg, chip_fg);
                                    ui.add_space(10.0);
                                    ui.label(
                                        RichText::new(format!("Dalam {cd}"))
                                            .monospace()
                                            .strong()
                                            .size(20.0)
                                            .color(cd_color),
                                    );
                                }
                            });
                        });
                    });

                ui.add_space(14.0);

                // --- Layout 2 kolom seimbang: Kiri = 8 Waktu Hari Ini, Kanan = Kota & Adzan ---
                let gap = 16.0;
                let left_w = ((total_w - gap) * 0.45).clamp(290.0, 390.0);
                let right_w = (total_w - gap - left_w).max(310.0);

                let mut config_changed = false;
                let mut config_log: Option<String> = None;
                let mut picked_city: Option<(String, String)> = None;

                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;

                    // === KOLOM KIRI: Jadwal 8 Waktu Hari Ini ===
                    ui.vertical(|ui| {
                        ui.set_min_width(left_w);
                        ui.set_max_width(left_w);

                        theme::card_frame(tokens)
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(Margin::same(14))
                            .show(ui, |ui| {
                                let inner_w = (left_w - 28.0).max(240.0);
                                ui.set_min_width(inner_w);
                                ui.set_max_width(inner_w);

                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Jadwal Hari Ini")
                                            .size(14.5)
                                            .strong()
                                            .color(tokens.on_surface),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new("8 waktu")
                                                .size(11.5)
                                                .color(tokens.on_surface_variant),
                                        );
                                    });
                                });
                                ui.add_space(8.0);

                                // Header tabel 8 waktu
                                let w_name = inner_w - 134.0;
                                let w_time = 70.0;
                                let w_toggle = 64.0;
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 0.0;
                                    table_cell(ui, w_name, 26.0, Align::Min, false, tokens, |ui| {
                                        ui.label(
                                            RichText::new("Waktu")
                                                .size(11.5)
                                                .strong()
                                                .color(tokens.on_surface_variant),
                                        );
                                    });
                                    table_cell(
                                        ui,
                                        w_time,
                                        26.0,
                                        Align::Center,
                                        false,
                                        tokens,
                                        |ui| {
                                            ui.label(
                                                RichText::new("Jam")
                                                    .size(11.5)
                                                    .strong()
                                                    .color(tokens.on_surface_variant),
                                            );
                                        },
                                    );
                                    table_cell(
                                        ui,
                                        w_toggle,
                                        26.0,
                                        Align::Center,
                                        false,
                                        tokens,
                                        |ui| {
                                            ui.label(
                                                RichText::new("Adzan")
                                                    .size(11.5)
                                                    .strong()
                                                    .color(tokens.on_surface_variant),
                                            );
                                        },
                                    );
                                });
                                theme::paint_hairline(ui, tokens.outline_variant);

                                if let Some(ref day) = today_times {
                                    for (idx, (label, time_str, maybe_prayer)) in
                                        day.all_eight().into_iter().enumerate()
                                    {
                                        let is_next = maybe_prayer.is_some()
                                            && maybe_prayer == next_today_name;
                                        let row_fill = if is_next {
                                            tokens.primary_container
                                        } else {
                                            Color32::TRANSPARENT
                                        };
                                        let fg = if is_next {
                                            tokens.on_primary_container
                                        } else if maybe_prayer.is_some() {
                                            tokens.on_surface
                                        } else {
                                            tokens.on_surface_variant
                                        };

                                        Frame::new()
                                            .fill(row_fill)
                                            .corner_radius(CornerRadius::same(6))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 0.0;
                                                    table_cell(
                                                        ui,
                                                        w_name,
                                                        34.0,
                                                        Align::Min,
                                                        false,
                                                        tokens,
                                                        |ui| {
                                                            let mut txt = RichText::new(label)
                                                                .size(13.5)
                                                                .color(fg);
                                                            if maybe_prayer.is_some() {
                                                                txt = txt.strong();
                                                            }
                                                            ui.label(txt);
                                                            if is_next {
                                                                ui.add_space(6.0);
                                                                theme::status_chip(
                                                                    ui,
                                                                    "Berikutnya",
                                                                    tokens.primary,
                                                                    tokens.on_primary,
                                                                );
                                                            }
                                                        },
                                                    );
                                                    table_cell(
                                                        ui,
                                                        w_time,
                                                        34.0,
                                                        Align::Center,
                                                        false,
                                                        tokens,
                                                        |ui| {
                                                            ui.label(
                                                                RichText::new(time_str)
                                                                    .monospace()
                                                                    .strong()
                                                                    .size(14.0)
                                                                    .color(fg),
                                                            );
                                                        },
                                                    );
                                                    table_cell(
                                                        ui,
                                                        w_toggle,
                                                        34.0,
                                                        Align::Center,
                                                        false,
                                                        tokens,
                                                        |ui| {
                                                            if let Some(pname) = maybe_prayer {
                                                                let can_toggle = !locked
                                                                    && self
                                                                        .prayer_config
                                                                        .adzan_enabled;
                                                                let flag = self
                                                                    .prayer_config
                                                                    .per_prayer
                                                                    .enabled_mut(pname);
                                                                let resp = theme::material_switch(
                                                                    ui,
                                                                    flag,
                                                                    can_toggle,
                                                                    tokens,
                                                                );
                                                                let resp = if locked {
                                                                    resp.on_disabled_hover_text(
                                                                        lock_hint,
                                                                    )
                                                                } else if !self
                                                                    .prayer_config
                                                                    .adzan_enabled
                                                                {
                                                                    resp.on_disabled_hover_text(
                                                                        "Aktifkan Alarm Adzan global terlebih dahulu.",
                                                                    )
                                                                } else {
                                                                    resp
                                                                };
                                                                if resp.changed() {
                                                                    config_changed = true;
                                                                    let st = if *flag {
                                                                        "diaktifkan"
                                                                    } else {
                                                                        "dinonaktifkan"
                                                                    };
                                                                    config_log = Some(format!(
                                                                        "Adzan {} {st}.",
                                                                        pname.label()
                                                                    ));
                                                                }
                                                            } else {
                                                                ui.label(
                                                                    RichText::new("-")
                                                                        .size(12.5)
                                                                        .color(
                                                                            tokens
                                                                                .on_surface_variant,
                                                                        ),
                                                                );
                                                            }
                                                        },
                                                    );
                                                });
                                            });
                                        if idx < 7 {
                                            theme::paint_hairline(ui, tokens.row_rule);
                                        }
                                    }
                                } else {
                                    ui.add_space(18.0);
                                    ui.label(
                                        RichText::new(if fetching {
                                            "Sedang memuat jadwal sholat..."
                                        } else {
                                            "Jadwal hari ini belum tersedia. Klik 'Perbarui Jadwal' untuk mengunduh."
                                        })
                                        .size(13.0)
                                        .color(tokens.on_surface_variant),
                                    );
                                    ui.add_space(18.0);
                                }
                            });
                    });

                    ui.add_space(gap);

                    // === KOLOM KANAN: Pemilih Kota + Pengaturan Adzan ===
                    ui.vertical(|ui| {
                        ui.set_min_width(right_w);
                        ui.set_max_width(right_w);

                        // --- Kartu 1: Kota & Lokasi ---
                        theme::tonal_card_frame(tokens, 12)
                            .inner_margin(Margin::same(14))
                            .show(ui, |ui| {
                                let inner_w = (right_w - 28.0).max(260.0);
                                ui.set_min_width(inner_w);
                                ui.set_max_width(inner_w);

                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Kota Jadwal Sholat")
                                            .size(14.5)
                                            .strong()
                                            .color(tokens.on_surface),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "ID {}",
                                                self.prayer_config.city_id
                                            ))
                                            .monospace()
                                            .size(11.5)
                                            .color(tokens.on_surface_variant),
                                        );
                                    });
                                });
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Aktif: {}",
                                        self.prayer_config.city_name
                                    ))
                                    .size(13.0)
                                    .strong()
                                    .color(tokens.primary),
                                );
                                ui.add_space(8.0);

                                let load_btn_w = if self.prayer_cities.is_empty() {
                                    96.0
                                } else {
                                    0.0
                                };
                                let search_w = if load_btn_w > 0.0 {
                                    (inner_w - load_btn_w - 8.0).max(120.0)
                                } else {
                                    inner_w
                                };
                                ui.horizontal(|ui| {
                                    ui.add_enabled(
                                        !locked,
                                        egui::TextEdit::singleline(&mut self.prayer_city_search)
                                            .hint_text("Cari kota (mis. Jakarta, Depok, Bandung)...")
                                            .desired_width(search_w),
                                    )
                                    .on_disabled_hover_text(lock_hint);

                                    if load_btn_w > 0.0
                                        && ui
                                            .add_enabled(
                                                !self.prayer_cities_loading,
                                                theme::secondary_button(
                                                    if self.prayer_cities_loading {
                                                        "Memuat..."
                                                    } else {
                                                        "Muat Kota"
                                                    },
                                                    tokens,
                                                )
                                                .min_size(Vec2::new(load_btn_w, 28.0)),
                                            )
                                            .clicked()
                                    {
                                        self.trigger_prayer_cities_fetch(ctx.clone());
                                    }
                                });

                                ui.add_space(6.0);

                                if self.prayer_cities_loading && self.prayer_cities.is_empty() {
                                    ui.label(
                                        RichText::new("Mengunduh daftar kota dari MyQuran...")
                                            .size(12.0)
                                            .color(tokens.on_surface_variant),
                                    );
                                } else if !self.prayer_cities_error.is_empty()
                                    && self.prayer_cities.is_empty()
                                {
                                    ui.label(
                                        RichText::new(format!(
                                            "Gagal memuat daftar kota: {}",
                                            self.prayer_cities_error
                                        ))
                                        .size(12.0)
                                        .color(tokens.error),
                                    );
                                } else if !self.prayer_cities.is_empty() {
                                    let matches = prayer::filter_cities(
                                        &self.prayer_cities,
                                        &self.prayer_city_search,
                                    );
                                    let total_matches = matches.len();
                                    let cap = if self.prayer_city_search.trim().is_empty() {
                                        60
                                    } else {
                                        120
                                    };
                                    ui.label(
                                        RichText::new(if total_matches > cap {
                                            format!(
                                                "Menampilkan {cap} dari {total_matches} kota. Ketik nama kota untuk menyaring."
                                            )
                                        } else {
                                            format!("{total_matches} kota ditemukan.")
                                        })
                                        .size(11.5)
                                        .color(tokens.on_surface_variant),
                                    );
                                    ui.add_space(4.0);

                                    Frame::new()
                                        .fill(tokens.surface_container_low)
                                        .stroke(Stroke::new(1.0_f32, tokens.outline_variant))
                                        .corner_radius(CornerRadius::same(8))
                                        .inner_margin(Margin::same(6))
                                        .show(ui, |ui| {
                                            egui::ScrollArea::vertical()
                                                .id_salt("prayer_city_picker_scroll")
                                                .max_height(104.0)
                                                .auto_shrink([false, true])
                                                .show(ui, |ui| {
                                                    let row_w =
                                                        (ui.available_width() - 4.0).max(160.0);
                                                    for city in matches.into_iter().take(cap) {
                                                        let is_sel = city.id
                                                            == self.prayer_config.city_id;
                                                        let fill = if is_sel {
                                                            tokens.primary_container
                                                        } else {
                                                            Color32::TRANSPARENT
                                                        };
                                                        let fg = if is_sel {
                                                            tokens.on_primary_container
                                                        } else {
                                                            tokens.on_surface
                                                        };
                                                        let label = if is_sel {
                                                            format!("{}  (Aktif)", city.lokasi)
                                                        } else {
                                                            city.lokasi.clone()
                                                        };
                                                        let btn = egui::Button::new(
                                                            RichText::new(label)
                                                                .size(12.5)
                                                                .color(fg),
                                                        )
                                                        .fill(fill)
                                                        .stroke(Stroke::NONE)
                                                        .corner_radius(CornerRadius::same(6))
                                                        .min_size(Vec2::new(row_w, 26.0));
                                                        let resp = ui.add_enabled(!locked, btn);
                                                        let resp = if locked {
                                                            resp.on_disabled_hover_text(lock_hint)
                                                        } else {
                                                            resp
                                                        };
                                                        if resp.clicked() && !is_sel {
                                                            picked_city = Some((
                                                                city.id.clone(),
                                                                city.lokasi.clone(),
                                                            ));
                                                        }
                                                    }
                                                });
                                        });
                                }
                            });

                        ui.add_space(12.0);

                        // --- Kartu 2: Pengaturan Alarm Adzan ---
                        theme::tonal_card_frame(tokens, 12)
                            .inner_margin(Margin::same(14))
                            .show(ui, |ui| {
                                let inner_w = (right_w - 28.0).max(260.0);
                                ui.set_min_width(inner_w);
                                ui.set_max_width(inner_w);

                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Alarm Adzan Otomatis")
                                            .size(14.5)
                                            .strong()
                                            .color(tokens.on_surface),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let resp = theme::material_switch(
                                            ui,
                                            &mut self.prayer_config.adzan_enabled,
                                            !locked,
                                            tokens,
                                        );
                                        let resp = if locked {
                                            resp.on_disabled_hover_text(lock_hint)
                                        } else {
                                            resp
                                        };
                                        if resp.changed() {
                                            config_changed = true;
                                            let st = if self.prayer_config.adzan_enabled {
                                                "diaktifkan"
                                            } else {
                                                "dinonaktifkan"
                                            };
                                            config_log =
                                                Some(format!("Alarm adzan global {st}."));
                                        }
                                    });
                                });
                                ui.add_space(3.0);
                                ui.label(
                                    RichText::new(
                                        "Bunyi tepat waktu (independen dari bel sekolah, tanpa peringatan 5 menit).",
                                    )
                                    .size(11.5)
                                    .color(tokens.on_surface_variant),
                                );

                                ui.add_space(10.0);
                                theme::paint_hairline(ui, tokens.outline_variant);
                                ui.add_space(10.0);

                                // --- 1) File suara adzan umum (Dzuhur, Ashar, Maghrib, Isya) ---
                                ui.label(
                                    RichText::new(
                                        "Suara adzan umum (Dzuhur, Ashar, Maghrib, Isya)",
                                    )
                                    .size(12.5)
                                    .strong()
                                    .color(tokens.on_surface),
                                );
                                ui.add_space(4.0);

                                let has_sound = !self.prayer_config.adzan_sound.trim().is_empty();
                                let clear_w = if has_sound { 54.0 } else { 0.0 };
                                let pick_w = 70.0;
                                let extra_gap = if has_sound { 12.0 } else { 6.0 };
                                let field_w = (inner_w - pick_w - clear_w - extra_gap).max(110.0);

                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let mut display_path = if has_sound {
                                        short_sound_label(&self.prayer_config.adzan_sound, 32)
                                    } else {
                                        String::new()
                                    };
                                    ui.add_enabled(
                                        false,
                                        egui::TextEdit::singleline(&mut display_path)
                                            .hint_text("Kosong = pakai beep bawaan")
                                            .desired_width(field_w),
                                    )
                                    .on_disabled_hover_text(if has_sound {
                                        self.prayer_config.adzan_sound.as_str()
                                    } else {
                                        "Belum ada file adzan umum; akan memakai beep bawaan."
                                    });

                                    if ui
                                        .add_enabled(
                                            !locked,
                                            theme::tonal_button("Pilih...", tokens)
                                                .min_size(Vec2::new(pick_w, 28.0)),
                                        )
                                        .on_disabled_hover_text(lock_hint)
                                        .clicked()
                                    {
                                        if let Some(p) = rfd::FileDialog::new()
                                            .add_filter("Audio", &["mp3", "wav"])
                                            .pick_file()
                                        {
                                            let copied = self
                                                .copy_sound_to_app(&p.to_string_lossy());
                                            self.prayer_config.adzan_sound = copied.clone();
                                            config_changed = true;
                                            config_log = Some(format!(
                                                "File suara adzan umum dipilih: {copied}"
                                            ));
                                        }
                                    }

                                    if has_sound
                                        && ui
                                            .add_enabled(
                                                !locked,
                                                theme::row_pill_button("Hapus", true, false, tokens)
                                                    .min_size(Vec2::new(clear_w, 28.0)),
                                            )
                                            .on_disabled_hover_text(lock_hint)
                                            .clicked()
                                    {
                                        self.prayer_config.adzan_sound.clear();
                                        config_changed = true;
                                        config_log = Some(
                                            "File suara adzan umum dikosongkan (pakai beep bawaan)."
                                                .to_string(),
                                        );
                                    }
                                });

                                if has_sound
                                    && !std::path::Path::new(self.prayer_config.adzan_sound.trim())
                                        .exists()
                                {
                                    ui.add_space(3.0);
                                    ui.label(
                                        RichText::new(
                                            "File suara adzan umum tidak ditemukan; akan memakai beep bawaan.",
                                        )
                                        .size(11.5)
                                        .color(tokens.error),
                                    );
                                }

                                ui.add_space(10.0);

                                // --- 2) File suara khusus Adzan Subuh ---
                                ui.label(
                                    RichText::new("Suara adzan Subuh (khusus Fajr)")
                                        .size(12.5)
                                        .strong()
                                        .color(tokens.on_surface),
                                );
                                ui.add_space(4.0);

                                let has_subuh =
                                    !self.prayer_config.adzan_subuh_sound.trim().is_empty();
                                let clear_s_w = if has_subuh { 54.0 } else { 0.0 };
                                let extra_s_gap = if has_subuh { 12.0 } else { 6.0 };
                                let field_s_w =
                                    (inner_w - pick_w - clear_s_w - extra_s_gap).max(110.0);

                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let mut display_subuh = if has_subuh {
                                        short_sound_label(&self.prayer_config.adzan_subuh_sound, 32)
                                    } else {
                                        String::new()
                                    };
                                    ui.add_enabled(
                                        false,
                                        egui::TextEdit::singleline(&mut display_subuh)
                                            .hint_text("Kosong = pakai beep bawaan")
                                            .desired_width(field_s_w),
                                    )
                                    .on_disabled_hover_text(if has_subuh {
                                        self.prayer_config.adzan_subuh_sound.as_str()
                                    } else {
                                        "Belum ada file adzan Subuh; akan memakai beep bawaan."
                                    });

                                    if ui
                                        .add_enabled(
                                            !locked,
                                            theme::tonal_button("Pilih...", tokens)
                                                .min_size(Vec2::new(pick_w, 28.0)),
                                        )
                                        .on_disabled_hover_text(lock_hint)
                                        .clicked()
                                    {
                                        if let Some(p) = rfd::FileDialog::new()
                                            .add_filter("Audio", &["mp3", "wav"])
                                            .pick_file()
                                        {
                                            let copied = self
                                                .copy_sound_to_app(&p.to_string_lossy());
                                            self.prayer_config.adzan_subuh_sound = copied.clone();
                                            config_changed = true;
                                            config_log = Some(format!(
                                                "File suara adzan Subuh dipilih: {copied}"
                                            ));
                                        }
                                    }

                                    if has_subuh
                                        && ui
                                            .add_enabled(
                                                !locked,
                                                theme::row_pill_button("Hapus", true, false, tokens)
                                                    .min_size(Vec2::new(clear_s_w, 28.0)),
                                            )
                                            .on_disabled_hover_text(lock_hint)
                                            .clicked()
                                    {
                                        self.prayer_config.adzan_subuh_sound.clear();
                                        config_changed = true;
                                        config_log = Some(
                                            "File suara adzan Subuh dikosongkan (pakai beep bawaan)."
                                                .to_string(),
                                        );
                                    }
                                });

                                if has_subuh
                                    && !std::path::Path::new(
                                        self.prayer_config.adzan_subuh_sound.trim(),
                                    )
                                    .exists()
                                {
                                    ui.add_space(3.0);
                                    ui.label(
                                        RichText::new(
                                            "File suara adzan Subuh tidak ditemukan; akan memakai beep bawaan.",
                                        )
                                        .size(11.5)
                                        .color(tokens.error),
                                    );
                                }

                                ui.add_space(10.0);

                                // Volume adzan + tombol Tes Adzan, Tes Adzan Subuh & Stop Adzan
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Volume")
                                            .size(12.5)
                                            .color(tokens.on_surface_variant),
                                    );
                                    let vol_resp = ui.add_enabled(
                                        !locked,
                                        egui::Slider::new(
                                            &mut self.prayer_config.adzan_volume,
                                            0.0..=1.0,
                                        )
                                        .show_value(false),
                                    );
                                    if vol_resp.changed() {
                                        config_changed = true;
                                    }
                                    ui.add_space(4.0);
                                    let pct =
                                        (self.prayer_config.adzan_volume * 100.0).round() as u32;
                                    ui.label(
                                        RichText::new(format!("{pct}%"))
                                            .monospace()
                                            .size(12.0)
                                            .color(tokens.on_surface),
                                    );
                                });

                                ui.add_space(10.0);

                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    if ui
                                        .add(
                                            theme::tonal_button("Tes Adzan", tokens)
                                                .min_size(Vec2::new(92.0, 30.0)),
                                        )
                                        .on_hover_text(
                                            "Putar suara adzan umum (Dzuhur, Ashar, Maghrib, Isya)",
                                        )
                                        .clicked()
                                    {
                                        self.test_adzan(false);
                                    }
                                    if ui
                                        .add(
                                            theme::tonal_button("Tes Subuh", tokens)
                                                .min_size(Vec2::new(92.0, 30.0)),
                                        )
                                        .on_hover_text("Putar suara khusus adzan Subuh")
                                        .clicked()
                                    {
                                        self.test_adzan(true);
                                    }
                                    if ui
                                        .add(
                                            theme::secondary_button("Stop Adzan", tokens)
                                                .min_size(Vec2::new(92.0, 30.0)),
                                        )
                                        .on_hover_text("Hentikan suara adzan yang sedang diputar")
                                        .clicked()
                                    {
                                        self.stop_adzan();
                                    }
                                });
                            });
                    });
                });

                if config_changed {
                    let _ = self.prayer_config.save();
                }
                if let Some(msg) = config_log {
                    self.status = msg.clone();
                    self.push_log(&msg);
                }
                if let Some((cid, cname)) = picked_city {
                    self.select_prayer_city(cid, cname, ctx.clone());
                }
            });
    }

    /// Halaman 3: `Tanggal Khusus` dengan format tanggal Indonesia (`DD-MM-YYYY`).
    fn draw_special_dates_view(&mut self, ui: &mut egui::Ui, tokens: &PaletteTokens) {
        let locked = self.pin_locked;
        let lock_hint = "Pengaturan terkunci. Buka kunci dengan PIN di panel kiri.";

        ui.label(
            RichText::new("Tanggal Khusus")
                .size(20.0)
                .strong()
                .color(tokens.on_surface),
        );
        ui.label(
            RichText::new(
                "Ganti atau matikan bel pada tanggal tertentu tanpa mengubah jadwal rutin harian.",
            )
            .size(13.0)
            .color(tokens.on_surface_variant),
        );
        ui.add_space(14.0);

        let total_w = ui.available_width();
        let gap = 16.0;
        let left_w = ((total_w - gap) * 0.46).max(290.0);
        let right_w = (total_w - gap - left_w).max(290.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;

            // Kolom kiri: Formulir Atur Tanggal Khusus (format Indonesia)
            ui.vertical(|ui| {
                ui.set_min_width(left_w);
                ui.set_max_width(left_w);
                theme::card_frame(tokens)
                    .inner_margin(Margin::same(16))
                    .show(ui, |ui| {
                        let inner = left_w - 32.0;
                        ui.set_min_width(inner);
                        ui.set_max_width(inner);

                        ui.label(
                            RichText::new("Atur Tanggal")
                                .size(15.0)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.add_space(10.0);

                        ui.label(
                            RichText::new("Tanggal (DD-MM-YYYY)")
                                .size(12.5)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.special_date_input)
                                    .hint_text("28-11-2026")
                                    .desired_width(140.0),
                            );
                            if ui
                                .add(theme::row_pill_button("Hari ini", false, false, tokens))
                                .clicked()
                            {
                                self.special_date_input =
                                    Local::now().format("%d-%m-%Y").to_string();
                            }
                            if ui
                                .add(theme::row_pill_button("Besok", false, false, tokens))
                                .clicked()
                            {
                                let tomorrow = Local::now().date_naive() + Duration::days(1);
                                self.special_date_input = tomorrow.format("%d-%m-%Y").to_string();
                            }
                        });

                        // Pratinjau tanggal bahasa Indonesia langsung
                        ui.add_space(4.0);
                        match parse_special_date_input(&self.special_date_input) {
                            Some(d) => {
                                ui.label(
                                    RichText::new(format!(
                                        "Terbaca: {}",
                                        format_naive_date_id(d)
                                    ))
                                    .size(12.0)
                                    .color(tokens.primary),
                                );
                            }
                            None => {
                                ui.label(
                                    RichText::new(
                                        "Format Indonesia: DD-MM-YYYY, contoh 25-12-2026.",
                                    )
                                    .size(12.0)
                                    .color(tokens.error),
                                );
                            }
                        }

                        ui.add_space(10.0);
                        ui.label(
                            RichText::new("Aturan bel")
                                .size(12.5)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.radio_value(
                                &mut self.special_mode_input,
                                SpecialDateMode::Off,
                                "Libur (bel mati)",
                            );
                            ui.radio_value(
                                &mut self.special_mode_input,
                                SpecialDateMode::Template,
                                "Pakai Template",
                            );
                        });

                        if self.special_mode_input == SpecialDateMode::Template {
                            ui.add_space(6.0);
                            let tpl_name = TEMPLATE_PRESETS
                                .get(self.special_template_input)
                                .map(|&(_, n)| n)
                                .unwrap_or("Ujian");
                            egui::ComboBox::from_id_salt("special_tpl_combo")
                                .width(190.0)
                                .selected_text(tpl_name)
                                .show_ui(ui, |ui| {
                                    for (idx, &(_, name)) in TEMPLATE_PRESETS.iter().enumerate() {
                                        ui.selectable_value(
                                            &mut self.special_template_input,
                                            idx,
                                            name,
                                        );
                                    }
                                });
                        }

                        ui.add_space(10.0);
                        ui.label(
                            RichText::new("Catatan (opsional)")
                                .size(12.5)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.add_space(4.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.special_note_input)
                                .hint_text("Contoh: Libur Semester / Ujian")
                                .desired_width(inner),
                        );

                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(
                                    !locked,
                                    theme::filled_button("Simpan Tanggal", tokens)
                                        .min_size(Vec2::new(136.0, 32.0)),
                                )
                                .on_disabled_hover_text(lock_hint)
                                .clicked()
                            {
                                self.save_special_date();
                            }
                        });

                        if !self.status.is_empty() {
                            ui.add_space(8.0);
                            let col = if is_error_status(&self.status) {
                                tokens.error
                            } else {
                                tokens.on_surface_variant
                            };
                            ui.label(RichText::new(&self.status).size(12.0).color(col));
                        }
                    });
            });

            ui.add_space(gap);

            // Kolom kanan: Daftar Tanggal Khusus tersimpan (format Indonesia)
            ui.vertical(|ui| {
                ui.set_min_width(right_w);
                ui.set_max_width(right_w);
                theme::card_frame(tokens)
                    .inner_margin(Margin::same(16))
                    .show(ui, |ui| {
                        let inner = right_w - 32.0;
                        ui.set_min_width(inner);
                        ui.set_max_width(inner);

                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Daftar Tanggal Khusus")
                                    .size(15.0)
                                    .strong()
                                    .color(tokens.on_surface),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{} tanggal",
                                        self.special_dates.entries.len()
                                    ))
                                    .size(12.0)
                                    .color(tokens.on_surface_variant),
                                );
                            });
                        });
                        ui.add_space(8.0);
                        theme::paint_hairline(ui, tokens.outline_variant);
                        ui.add_space(8.0);

                        if self.special_dates.entries.is_empty() {
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new("Belum ada tanggal khusus yang diatur.")
                                    .color(tokens.on_surface),
                            );
                            ui.label(
                                RichText::new(
                                    "Isi tanggal (DD-MM-YYYY) di sebelah kiri lalu klik 'Simpan Tanggal'.",
                                )
                                .size(12.0)
                                .color(tokens.on_surface_variant),
                            );
                        } else {
                            let entries = self.special_dates.entries.clone();
                            let mut to_remove: Option<String> = None;
                            egui::ScrollArea::vertical()
                                .id_salt("special_dates_scroll")
                                .show(ui, |ui| {
                                    for (idx, entry) in entries.iter().enumerate() {
                                        let (chip_date, full_id) =
                                            match NaiveDate::parse_from_str(&entry.date, "%Y-%m-%d")
                                            {
                                                Ok(d) => (
                                                    d.format("%d/%m/%Y").to_string(),
                                                    format_naive_date_ringkas_id(d),
                                                ),
                                                Err(_) => (entry.date.clone(), String::new()),
                                            };
                                        ui.horizontal(|ui| {
                                            ui.set_min_height(36.0);
                                            theme::status_chip(
                                                ui,
                                                &chip_date,
                                                tokens.primary_container,
                                                tokens.on_primary_container,
                                            );
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 0.0;
                                                ui.label(
                                                    RichText::new(entry.summary())
                                                        .size(13.0)
                                                        .strong()
                                                        .color(tokens.on_surface),
                                                );
                                                if !full_id.is_empty() {
                                                    ui.label(
                                                        RichText::new(&full_id)
                                                            .size(11.5)
                                                            .color(tokens.on_surface_variant),
                                                    );
                                                }
                                            });
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if ui
                                                        .add_enabled(
                                                            !locked,
                                                            theme::row_pill_button(
                                                                "Hapus", true, false, tokens,
                                                            ),
                                                        )
                                                        .clicked()
                                                    {
                                                        to_remove = Some(entry.date.clone());
                                                    }
                                                },
                                            );
                                        });
                                        if idx + 1 < entries.len() {
                                            ui.add_space(4.0);
                                            theme::paint_hairline(ui, tokens.row_rule);
                                            ui.add_space(4.0);
                                        }
                                    }
                                });
                            if let Some(date) = to_remove {
                                if let Some(entry) =
                                    self.special_dates.entries.iter().find(|e| e.date == date)
                                {
                                    let display = NaiveDate::parse_from_str(&entry.date, "%Y-%m-%d")
                                        .map(format_naive_date_id)
                                        .unwrap_or_else(|_| entry.date.clone());
                                    self.pending_delete = Some(PendingDelete::SpecialDate {
                                        date_iso: entry.date.clone(),
                                        display,
                                        summary: entry.summary(),
                                    });
                                }
                            }
                        }
                    });
            });
        });
    }

    /// Halaman 4: `Pengaturan` dengan 4 kartu Material 2 kolom sejajar presisi.
    fn draw_settings_view(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        tokens: &PaletteTokens,
    ) {
        let locked = self.pin_locked;
        let lock_hint = "Pengaturan terkunci. Buka kunci dengan PIN terlebih dulu.";

        ui.label(
            RichText::new("Pengaturan")
                .size(20.0)
                .strong()
                .color(tokens.on_surface),
        );
        ui.label(
            RichText::new(
                "Tema Material Design 3, preset template jadwal, cadangan data, dan keamanan PIN.",
            )
            .size(13.0)
            .color(tokens.on_surface_variant),
        );
        ui.add_space(12.0);

        let mut theme_changed = false;
        let mut font_changed = false;
        let mut display_changed = false;
        let content_w = (ui.available_width() - 14.0).max(520.0);

        egui::ScrollArea::vertical()
            .id_salt("settings_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_min_width(content_w);
                ui.set_max_width(content_w);

                // --- Bagian 1: Tampilan & Tema ---
                let active_theme_summary = format!(
                    "Aktif: {} ({}) · {}",
                    self.theme.palette.label(),
                    self.theme.mode.label(),
                    self.theme.font.label()
                );
                settings_section(
                    ui,
                    content_w,
                    tokens,
                    "Tampilan & Tema",
                    "Pilih mode terang/gelap, jenis font, serta palet warna Material Design 3.",
                    Some(&active_theme_summary),
                    |ui, inner_w| {
                        ui.label(
                            RichText::new("Mode tampilan")
                                .size(12.5)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.add_space(6.0);
                        let half = (inner_w - 8.0) / 2.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                                let selected = self.theme.mode == mode;
                                let btn = if selected {
                                    theme::tonal_button(mode.label(), tokens)
                                        .stroke(Stroke::new(1.5_f32, tokens.primary))
                                } else {
                                    theme::secondary_button(mode.label(), tokens)
                                };
                                if ui.add_sized([half, 32.0], btn).clicked() && !selected {
                                    self.theme.mode = mode;
                                    theme_changed = true;
                                }
                            }
                        });

                        ui.add_space(12.0);
                        ui.label(
                            RichText::new("Jenis font")
                                .size(12.5)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.add_space(6.0);
                        let font_gap = 6.0;
                        let font_w = (inner_w - font_gap * 3.0) / 4.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = font_gap;
                            for font in ThemeFont::ALL {
                                let selected = self.theme.font == font;
                                if theme::filter_chip(ui, font.label(), font_w, selected, true, tokens)
                                    .clicked()
                                    && !selected
                                {
                                    self.theme.font = font;
                                    font_changed = true;
                                }
                            }
                        });

                        ui.add_space(12.0);
                        ui.label(
                            RichText::new("Palet warna")
                                .size(12.5)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.add_space(6.0);

                        for palette in ThemePalette::ALL {
                            let preview = theme::tokens_for(palette, self.theme.mode);
                            let selected = self.theme.palette == palette;
                            let (rect, resp) = ui.allocate_exact_size(
                                Vec2::new(inner_w, 34.0),
                                egui::Sense::click(),
                            );
                            let hovered = resp.hovered();
                            let focused = resp.has_focus();

                            let row_bg = if selected {
                                tokens.primary_container
                            } else if hovered {
                                tokens.surface_container_high
                            } else {
                                tokens.surface_container_low
                            };
                            let row_border = if focused {
                                Stroke::new(2.0_f32, tokens.focus_ring)
                            } else if selected {
                                Stroke::new(1.5_f32, tokens.primary)
                            } else {
                                Stroke::new(1.0_f32, tokens.outline_variant)
                            };
                            let label_fg = if selected {
                                tokens.on_primary_container
                            } else {
                                tokens.on_surface
                            };

                            let painter = ui.painter();
                            painter.rect(
                                rect,
                                CornerRadius::same(8),
                                row_bg,
                                row_border,
                                egui::StrokeKind::Inside,
                            );

                            let cy = rect.center().y;
                            for (center, fill) in [
                                Pos2::new(rect.left() + 18.0, cy),
                                Pos2::new(rect.left() + 32.0, cy),
                                Pos2::new(rect.left() + 46.0, cy),
                            ]
                            .into_iter()
                            .zip([preview.primary, preview.primary_container, preview.bg])
                            {
                                painter.circle(
                                    center,
                                    6.0,
                                    fill,
                                    Stroke::new(1.0_f32, preview.outline),
                                );
                            }

                            painter.text(
                                Pos2::new(rect.left() + 62.0, cy),
                                egui::Align2::LEFT_CENTER,
                                palette.label(),
                                egui::FontId::proportional(13.0),
                                label_fg,
                            );

                            if selected {
                                painter.text(
                                    Pos2::new(rect.right() - 12.0, cy),
                                    egui::Align2::RIGHT_CENTER,
                                    "Aktif",
                                    egui::FontId::proportional(11.5),
                                    tokens.on_primary_container,
                                );
                            }

                            if resp.clicked() && !selected {
                                self.theme.palette = palette;
                                theme_changed = true;
                            }
                            ui.add_space(4.0);
                        }
                    },
                );

                ui.add_space(14.0);

                // --- Bagian 2: Resolusi & Skala Layar ---
                let scale_pct = (self.theme.display.zoom_factor() * 100.0).round() as u32;
                let display_summary = format!(
                    "Aktif: {} ({scale_pct}%)",
                    self.theme.display.label()
                );
                let screen_rect = ctx.screen_rect();
                let ppp = ctx.pixels_per_point();
                let phys_w = (screen_rect.width() * ppp).round() as u32;
                let phys_h = (screen_rect.height() * ppp).round() as u32;
                let is_fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));

                settings_section(
                    ui,
                    content_w,
                    tokens,
                    "Resolusi & Skala Layar",
                    "Sesuaikan kepadatan tampilan dan ukuran jendela untuk layar HD (1360x768), Full HD (1920x1080), atau TV layar besar.",
                    Some(&display_summary),
                    |ui, inner_w| {
                        ui.label(
                            RichText::new("Preset resolusi & skala tampilan")
                                .size(12.5)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.add_space(6.0);
                        let chip_gap = 6.0;
                        let chip_w = (inner_w - chip_gap * 3.0) / 4.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = chip_gap;
                            for preset in DisplayPreset::ALL {
                                let selected = self.theme.display == preset;
                                if theme::filter_chip(
                                    ui,
                                    preset.label(),
                                    chip_w,
                                    selected,
                                    true,
                                    tokens,
                                )
                                .clicked()
                                    && !selected
                                {
                                    self.theme.display = preset;
                                    display_changed = true;
                                }
                            }
                        });
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(self.theme.display.description())
                                .size(11.5)
                                .color(tokens.on_surface_variant),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!(
                                "Area jendela saat ini: {} x {} px  (skala tampilan {}%)",
                                phys_w, phys_h, scale_pct
                            ))
                            .monospace()
                            .size(11.5)
                            .color(tokens.on_surface_variant),
                        );

                        ui.add_space(12.0);
                        theme::paint_hairline(ui, tokens.outline_variant);
                        ui.add_space(10.0);

                        ui.label(
                            RichText::new("Ukuran jendela cepat")
                                .size(12.5)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.add_space(6.0);
                        let btn_w = (inner_w - chip_gap * 3.0) / 4.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = chip_gap;
                            if ui
                                .add_sized(
                                    [btn_w, 30.0],
                                    theme::secondary_button("1020x660", tokens),
                                )
                                .on_hover_text("Kembalikan ukuran jendela standar (1020 x 660)")
                                .clicked()
                            {
                                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
                                ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
                                ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(
                                    1020.0, 660.0,
                                )));
                            }
                            if ui
                                .add_sized(
                                    [btn_w, 30.0],
                                    theme::secondary_button("HD 1340x720", tokens),
                                )
                                .on_hover_text("Ukuran jendela pas untuk layar 1360x768 tanpa terpotong taskbar")
                                .clicked()
                            {
                                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
                                ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
                                ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(
                                    1340.0, 720.0,
                                )));
                            }
                            if ui
                                .add_sized(
                                    [btn_w, 30.0],
                                    theme::secondary_button("Maksimalkan", tokens),
                                )
                                .on_hover_text("Maksimalkan jendela mengikuti ukuran layar monitor")
                                .clicked()
                            {
                                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
                                ctx.send_viewport_cmd(ViewportCommand::Maximized(true));
                            }
                            let fs_lbl = if is_fullscreen {
                                "Keluar Penuh"
                            } else {
                                "Layar Penuh"
                            };
                            if ui
                                .add_sized([btn_w, 30.0], theme::secondary_button(fs_lbl, tokens))
                                .on_hover_text("Alihkan mode layar penuh (fullscreen)")
                                .clicked()
                            {
                                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(!is_fullscreen));
                            }
                        });
                    },
                );

                ui.add_space(14.0);

                // --- Bagian 2: Template Jadwal ---
                settings_section(
                    ui,
                    content_w,
                    tokens,
                    "Template Jadwal",
                    "Simpan susunan jadwal saat ini ke salah satu preset agar mudah diterapkan ulang dari halaman Jadwal Bel.",
                    Some("Folder: data/templates/"),
                    |ui, _inner_w| {
                        let selected_name = TEMPLATE_PRESETS
                            .get(self.selected_template)
                            .map(|&(_, name)| name)
                            .unwrap_or("Normal");
                        ui.label(
                            RichText::new("Preset tujuan")
                                .size(12.5)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            egui::ComboBox::from_id_salt("settings_template_combo")
                                .width(160.0)
                                .selected_text(selected_name)
                                .show_ui(ui, |ui| {
                                    for (idx, &(_, name)) in TEMPLATE_PRESETS.iter().enumerate() {
                                        ui.selectable_value(&mut self.selected_template, idx, name);
                                    }
                                });
                            if ui
                                .add_enabled(
                                    !locked,
                                    theme::tonal_button("Simpan Jadwal ke Template", tokens)
                                        .min_size(Vec2::new(0.0, 28.0)),
                                )
                                .on_disabled_hover_text(lock_hint)
                                .clicked()
                            {
                                self.save_current_to_template();
                            }
                        });
                    },
                );

                ui.add_space(14.0);

                // --- Bagian 3: Cadangan & Sistem ---
                settings_section(
                    ui,
                    content_w,
                    tokens,
                    "Cadangan & Sistem",
                    "Ekspor/pulihkan file jadwal JSON dan atur startup Windows.",
                    None,
                    |ui, _inner_w| {
                        ui.label(
                            RichText::new("Cadangan file jadwal")
                                .size(12.5)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    theme::secondary_button("Backup Jadwal…", tokens)
                                        .min_size(Vec2::new(0.0, 30.0)),
                                )
                                .clicked()
                            {
                                self.backup_schedule();
                            }
                            if ui
                                .add_enabled(
                                    !locked,
                                    theme::secondary_button("Restore Jadwal…", tokens)
                                        .min_size(Vec2::new(0.0, 30.0)),
                                )
                                .on_disabled_hover_text(lock_hint)
                                .clicked()
                            {
                                self.restore_schedule();
                            }
                        });

                        ui.add_space(12.0);
                        theme::paint_hairline(ui, tokens.row_rule);
                        ui.add_space(10.0);

                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.label(
                                    RichText::new("Auto-start Windows")
                                        .size(13.0)
                                        .strong()
                                        .color(tokens.on_surface),
                                );
                                ui.label(
                                    RichText::new(
                                        "Jalankan Bel Sekolah otomatis saat Windows menyala.",
                                    )
                                    .size(12.0)
                                    .color(tokens.on_surface_variant),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                theme::material_switch(ui, &mut self.autostart, !locked, tokens)
                                    .on_disabled_hover_text(lock_hint);
                            });
                        });
                    },
                );

                ui.add_space(14.0);

                // --- Bagian 4: Keamanan (Kunci PIN) ---
                let pin_state = if !self.pin_config.is_set() {
                    "Status: Belum diatur"
                } else if self.pin_locked {
                    "Status: Aktif (Terkunci)"
                } else {
                    "Status: Aktif (Terbuka)"
                };
                settings_section(
                    ui,
                    content_w,
                    tokens,
                    "Keamanan (Kunci PIN)",
                    "Kunci ubah/hapus jadwal agar aman dari perubahan tidak sengaja. Bel otomatis dan Bel Darurat tetap berjalan.",
                    Some(pin_state),
                    |ui, _inner_w| {
                        ui.horizontal(|ui| {
                            if self.pin_config.is_set() {
                                if self.pin_locked {
                                    if ui
                                        .add(
                                            theme::warning_button("Buka Kunci (PIN)", tokens)
                                                .min_size(Vec2::new(0.0, 30.0)),
                                        )
                                        .clicked()
                                    {
                                        self.open_pin_dialog(false);
                                    }
                                } else {
                                    if ui
                                        .add(
                                            theme::secondary_button("Kunci Sekarang", tokens)
                                                .min_size(Vec2::new(0.0, 30.0)),
                                        )
                                        .clicked()
                                    {
                                        self.pin_locked = true;
                                        self.editing = false;
                                        self.status = "Pengaturan dikunci dengan PIN.".to_string();
                                        self.push_log("Pengaturan dikunci dengan PIN.");
                                    }
                                    if ui
                                        .add(
                                            theme::secondary_button("Ubah / Hapus PIN", tokens)
                                                .min_size(Vec2::new(0.0, 30.0)),
                                        )
                                        .clicked()
                                    {
                                        self.open_pin_dialog(true);
                                    }
                                }
                            } else if ui
                                .add(
                                    theme::filled_button("Atur PIN", tokens)
                                        .min_size(Vec2::new(0.0, 30.0)),
                                )
                                .clicked()
                            {
                                self.open_pin_dialog(true);
                            }
                        });
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("Lupa PIN? Hapus file data/pin.json lalu buka ulang aplikasi.")
                                .size(12.0)
                                .color(tokens.on_surface_variant),
                        );
                    },
                );
                ui.add_space(16.0);
            });

        if font_changed {
            theme::apply_fonts(ctx, self.theme.font);
            self.theme.save();
            let msg = format!("Jenis font diubah ke {}.", self.theme.font.label());
            self.status = msg.clone();
            self.push_log(&msg);
        }
        if display_changed {
            self.theme.apply(ctx);
            self.theme.save();
            let msg = format!(
                "Resolusi & skala tampilan diubah ke {}.",
                self.theme.display.label()
            );
            self.status = msg.clone();
            self.push_log(&msg);
        }
        if theme_changed {
            self.theme.apply(ctx);
            self.theme.save();
            let msg = format!(
                "Tema diubah ke {} ({}).",
                self.theme.palette.label(),
                self.theme.mode.label()
            );
            self.status = msg.clone();
            self.push_log(&msg);
        }
    }

    /// Dialog Material Design 3 untuk Tambah / Edit Alarm (seluruh tepi kiri/kanan sejajar 444 px).
    fn draw_editor_dialog(&mut self, ctx: &egui::Context, tokens: &PaletteTokens) {
        let is_edit = self.edit_id.is_some();
        let title = if is_edit {
            "Edit Alarm"
        } else {
            "Tambah Alarm Baru"
        };
        let mut save = false;
        let mut cancel = false;

        let dialog_frame = Frame::new()
            .fill(tokens.surface_container_low)
            .stroke(Stroke::new(1.0_f32, tokens.outline_variant))
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(22))
            .shadow(ctx.style().visuals.window_shadow);

        egui::Window::new("editor_modal")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .order(Order::Foreground)
            .frame(dialog_frame)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                let w = 444.0;
                ui.set_min_width(w);
                ui.set_max_width(w);

                // Header dialog Material 3
                ui.horizontal(|ui| {
                    ui.set_width(w);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(
                            RichText::new(title)
                                .size(18.0)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.label(
                            RichText::new(
                                "Atur nama bel, waktu bunyi, hari aktif, audio, dan pengingat.",
                            )
                            .size(12.0)
                            .color(tokens.on_surface_variant),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                        if ui
                            .add_sized([28.0, 28.0], theme::row_pill_button("×", false, false, tokens))
                            .on_hover_text("Tutup (Esc)")
                            .clicked()
                        {
                            cancel = true;
                        }
                    });
                });

                ui.add_space(12.0);
                theme::paint_hairline(ui, tokens.outline_variant);
                ui.add_space(12.0);

                // 1. Nama Alarm (lebar penuh tepat `w`)
                ui.label(
                    RichText::new("Nama alarm")
                        .size(12.5)
                        .strong()
                        .color(tokens.on_surface),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.edit_name)
                        .hint_text("Contoh: MASUK, ISTIRAHAT, PULANG SEKOLAH")
                        .margin(Margin::symmetric(10, 6))
                        .desired_width(w),
                );

                ui.add_space(12.0);

                // 2. Baris 2 kolom terkunci: Jam bunyi (kiri) + Peringatan stepper (kanan)
                let col_gap = 16.0;
                let left_col = 200.0;
                let right_col = w - left_col - col_gap;

                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;

                    ui.vertical(|ui| {
                        ui.set_min_width(left_col);
                        ui.set_max_width(left_col);
                        ui.label(
                            RichText::new("Jam bunyi (HH:MM)")
                                .size(12.5)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let mut output = egui::TextEdit::singleline(&mut self.edit_time)
                                .font(egui::TextStyle::Monospace)
                                .hint_text("07:30")
                                .margin(Margin::symmetric(10, 6))
                                .desired_width(116.0)
                                .show(ui);
                            if output.response.changed() {
                                let raw_had_colon = self.edit_time.contains(':');
                                let formatted = format_time_input(&self.edit_time);
                                if formatted != self.edit_time {
                                    let now_has_colon = formatted.contains(':');
                                    let new_len = formatted.chars().count();
                                    self.edit_time = formatted;
                                    if let Some(range) = output.state.cursor.char_range() {
                                        let cur = range.primary.index;
                                        let next_idx = if !raw_had_colon && now_has_colon && cur >= 2 {
                                            (cur + 1).min(new_len)
                                        } else {
                                            cur.min(new_len)
                                        };
                                        output.state.cursor.set_char_range(Some(
                                            egui::text::CCursorRange::one(
                                                egui::text::CCursor::new(next_idx),
                                            ),
                                        ));
                                        output.state.store(ui.ctx(), output.response.id);
                                    }
                                }
                            }
                            ui.label(
                                RichText::new("24 jam")
                                    .size(11.5)
                                    .color(tokens.on_surface_variant),
                            );
                        });
                    });

                    ui.add_space(col_gap);

                    ui.vertical(|ui| {
                        ui.set_min_width(right_col);
                        ui.set_max_width(right_col);
                        ui.label(
                            RichText::new("Peringatan sebelum bel")
                                .size(12.5)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if ui
                                .add_sized([30.0, 29.0], theme::secondary_button("-", tokens))
                                .clicked()
                            {
                                self.edit_warning = self.edit_warning.saturating_sub(1);
                            }
                            let warn_label = if self.edit_warning == 0 {
                                "Mati".to_string()
                            } else {
                                format!("{} menit", self.edit_warning)
                            };
                            let val_w = right_col - 30.0 - 30.0 - 12.0;
                            let (val_rect, _) = ui.allocate_exact_size(
                                Vec2::new(val_w, 29.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().rect(
                                val_rect,
                                CornerRadius::same(6),
                                tokens.surface_container,
                                Stroke::new(1.0_f32, tokens.outline_variant),
                                egui::StrokeKind::Inside,
                            );
                            ui.painter().text(
                                val_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                warn_label,
                                egui::FontId::monospace(12.5),
                                tokens.on_surface,
                            );
                            if ui
                                .add_sized([30.0, 29.0], theme::secondary_button("+", tokens))
                                .clicked()
                            {
                                self.edit_warning = (self.edit_warning + 1).min(30);
                            }
                        });
                    });
                });

                ui.add_space(14.0);

                // 3. Hari aktif: 7 Material 3 Filter Chips rata penuh selebar `w`
                ui.horizontal(|ui| {
                    ui.set_width(w);
                    ui.label(
                        RichText::new("Hari aktif")
                            .size(12.5)
                            .strong()
                            .color(tokens.on_surface),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let is_everyday = self.edit_days == [true; 7];
                        let is_weekdays =
                            self.edit_days == [true, true, true, true, true, false, false];
                        if ui
                            .add(theme::row_pill_button(
                                "Sen-Jum",
                                false,
                                is_weekdays,
                                tokens,
                            ))
                            .clicked()
                        {
                            self.edit_days = [true, true, true, true, true, false, false];
                        }
                        if ui
                            .add(theme::row_pill_button(
                                "Setiap hari",
                                false,
                                is_everyday,
                                tokens,
                            ))
                            .clicked()
                        {
                            self.edit_days = [true; 7];
                        }
                    });
                });
                ui.add_space(6.0);
                let day_names = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];
                let chip_gap = 6.0;
                let chip_w = (w - chip_gap * 6.0) / 7.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = chip_gap;
                    for (i, name) in day_names.iter().enumerate() {
                        if theme::filter_chip(ui, name, chip_w, self.edit_days[i], true, tokens)
                            .clicked()
                        {
                            self.edit_days[i] = !self.edit_days[i];
                        }
                    }
                });

                ui.add_space(14.0);

                // 4. Sub-kartu tonal Audio & Volume (lebar luar tepat `w`)
                let sub_pad = 14.0;
                let sub_inner = w - sub_pad * 2.0;
                theme::tonal_card_frame(tokens, 10)
                    .inner_margin(Margin::same(sub_pad as i8))
                    .show(ui, |ui| {
                        ui.set_min_width(sub_inner);
                        ui.set_max_width(sub_inner);

                        ui.label(
                            RichText::new("File suara (MP3 / WAV)")
                                .size(12.5)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.add_space(5.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let pilih_w = 72.0;
                            let reset_w = if self.edit_sound.is_empty() { 0.0 } else { 58.0 };
                            let extra_gap = if self.edit_sound.is_empty() { 6.0 } else { 12.0 };
                            let input_w = (sub_inner - pilih_w - reset_w - extra_gap).max(150.0);

                            ui.add(
                                egui::TextEdit::singleline(&mut self.edit_sound)
                                    .hint_text("Kosong = pakai beep bawaan")
                                    .margin(Margin::symmetric(8, 5))
                                    .desired_width(input_w),
                            );
                            if ui
                                .add_sized([pilih_w, 28.0], theme::tonal_button("Pilih…", tokens))
                                .clicked()
                            {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("Audio", &["mp3", "wav"])
                                    .pick_file()
                                {
                                    self.edit_sound = path.to_string_lossy().to_string();
                                }
                            }
                            if !self.edit_sound.is_empty()
                                && ui
                                    .add_sized(
                                        [reset_w, 28.0],
                                        theme::row_pill_button("Reset", true, false, tokens),
                                    )
                                    .clicked()
                            {
                                self.edit_sound.clear();
                            }
                        });

                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.set_width(sub_inner);
                            ui.label(
                                RichText::new("Volume")
                                    .size(12.5)
                                    .strong()
                                    .color(tokens.on_surface),
                            );
                            ui.spacing_mut().slider_width = 180.0;
                            ui.add(
                                egui::Slider::new(&mut self.edit_volume, 0.0..=1.0)
                                    .show_value(false),
                            );
                            let pct = (self.edit_volume * 100.0).round() as u32;
                            ui.label(
                                RichText::new(format!("{pct}%"))
                                    .monospace()
                                    .strong()
                                    .size(12.5)
                                    .color(tokens.on_surface),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add_sized(
                                        [86.0, 28.0],
                                        theme::secondary_button("Tes Bunyi", tokens),
                                    )
                                    .clicked()
                                {
                                    let sound = self.edit_sound.clone();
                                    let vol = self.edit_volume;
                                    if self.audio.play_file(&sound, vol).is_err() {
                                        self.audio.play_beep(vol);
                                        self.push_log(
                                            "Tes bunyi: file belum ada, pakai beep bawaan.",
                                        );
                                    }
                                }
                            });
                        });
                    });

                ui.add_space(12.0);

                // 5. Status Alarm (lebar penuh tepat `w`)
                ui.horizontal(|ui| {
                    ui.set_width(w);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(
                            RichText::new("Status alarm aktif")
                                .size(13.0)
                                .strong()
                                .color(tokens.on_surface),
                        );
                        ui.label(
                            RichText::new("Jika dimatikan, alarm tetap tersimpan tanpa dibunyikan.")
                                .size(11.5)
                                .color(tokens.on_surface_variant),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        theme::material_switch(ui, &mut self.edit_enabled, true, tokens);
                    });
                });

                // Pratinjau bentrok langsung di dalam modal (non-blocking)
                if self.edit_enabled {
                    if let Some(clash) = self.find_editor_conflict() {
                        ui.add_space(8.0);
                        Frame::new()
                            .fill(tokens.warning_container)
                            .stroke(Stroke::new(1.0_f32, tokens.warning))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(10, 6))
                            .show(ui, |ui| {
                                ui.set_min_width(w - 20.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Perhatian: jam & hari ini bentrok dengan alarm aktif '{clash}'."
                                    ))
                                    .size(12.0)
                                    .strong()
                                    .color(tokens.on_warning_container),
                                );
                            });
                    }
                }

                if !self.edit_error.is_empty() {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(&self.edit_error)
                            .size(12.5)
                            .strong()
                            .color(tokens.error),
                    );
                }

                ui.add_space(14.0);
                theme::paint_hairline(ui, tokens.outline_variant);
                ui.add_space(12.0);

                // Footer aksi Material 3 (Tes Peringatan di kiri, Batal & Simpan di kanan)
                ui.horizontal(|ui| {
                    ui.set_width(w);
                    if ui
                        .add(
                            theme::secondary_button("Tes Peringatan", tokens)
                                .min_size(Vec2::new(112.0, 34.0)),
                        )
                        .on_hover_text("Tes tampilan popup peringatan desktop untuk alarm ini (tanpa suara)")
                        .clicked()
                    {
                        let n = self.edit_name.clone();
                        let t = normalize_time_str(&self.edit_time)
                            .unwrap_or_else(|| self.edit_time.clone());
                        let m = self.edit_warning;
                        self.test_warning_popup(&n, &t, m);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                theme::filled_button("Simpan Alarm", tokens)
                                    .min_size(Vec2::new(118.0, 34.0)),
                            )
                            .clicked()
                        {
                            save = true;
                        }
                        if ui
                            .add(
                                theme::secondary_button("Batal", tokens)
                                    .min_size(Vec2::new(78.0, 34.0)),
                            )
                            .clicked()
                        {
                            cancel = true;
                        }
                    });
                });
            });

        if cancel {
            self.editing = false;
            self.edit_error.clear();
        } else if save {
            self.save_editor();
        }
    }

    /// Cek apakah isian modal saat ini bentrok dengan alarm aktif lain di jadwal.
    fn find_editor_conflict(&self) -> Option<String> {
        let normalized = normalize_time_str(&self.edit_time)?;
        let target_time = chrono::NaiveTime::parse_from_str(&normalized, "%H:%M").ok()?;
        for a in &self.schedule.alarms {
            if !a.enabled || Some(a.id) == self.edit_id {
                continue;
            }
            if a.time_parsed() != Some(target_time) {
                continue;
            }
            let days = a.days.to_bools();
            if (0..7).any(|d| self.edit_days[d] && days[d]) {
                return Some(a.name.clone());
            }
        }
        None
    }

    pub fn start_new(&mut self) {
        self.editing = true;
        self.edit_id = None;
        self.edit_name = String::new();
        self.edit_time = "07:30".to_string();
        self.edit_days = Days::Weekdays.to_bools();
        self.edit_sound = String::new();
        self.edit_volume = 1.0;
        self.edit_warning = self.schedule.warning_default_minutes;
        self.edit_enabled = true;
        self.edit_error.clear();
    }

    pub fn start_edit(&mut self, id: u32) {
        if let Some(a) = self.schedule.alarms.iter().find(|a| a.id == id).cloned() {
            self.editing = true;
            self.edit_id = Some(id);
            self.edit_name = a.name;
            self.edit_time = a.time;
            self.edit_days = a.days.to_bools();
            self.edit_sound = a.sound;
            self.edit_volume = a.volume;
            self.edit_warning = a.warning_minutes;
            self.edit_enabled = a.enabled;
            self.edit_error.clear();
        }
    }

    pub fn clone_alarm(&mut self, id: u32) {
        if let Some(a) = self.schedule.alarms.iter().find(|a| a.id == id).cloned() {
            let mut copy = a.clone();
            copy.id = self.schedule.next_id();
            copy.name = format!("{} - Copy", a.name);
            self.schedule.alarms.push(copy);
            self.schedule.save();
            self.refresh_system_warnings();
            self.push_log(&format!("Alarm '{}' di-clone.", a.name));
        }
    }

    pub fn save_editor(&mut self) {
        let name = self.edit_name.trim().to_string();
        if name.is_empty() {
            self.edit_error = "Nama alarm wajib diisi.".to_string();
            return;
        }
        let Some(time) = normalize_time_str(&self.edit_time) else {
            self.edit_error = "Jam harus valid format 24 jam (00:00 sampai 23:59).".to_string();
            return;
        };
        self.edit_time = time.clone();
        if !self.edit_days.iter().any(|&on| on) {
            self.edit_error = "Pilih minimal satu hari aktif.".to_string();
            return;
        }
        self.edit_error.clear();
        let sound = self.copy_sound_to_app(&self.edit_sound);
        let days = Days::from_bools(self.edit_days);
        if let Some(id) = self.edit_id {
            if let Some(a) = self.schedule.alarms.iter_mut().find(|a| a.id == id) {
                a.name = name;
                a.time = time;
                a.days = days;
                a.sound = sound;
                a.volume = self.edit_volume;
                a.warning_minutes = self.edit_warning;
                a.enabled = self.edit_enabled;
            }
        } else {
            let alarm = Alarm {
                id: self.schedule.next_id(),
                time,
                days,
                name,
                sound,
                volume: self.edit_volume,
                warning_minutes: self.edit_warning,
                enabled: self.edit_enabled,
            };
            self.schedule.alarms.push(alarm);
        }
        self.schedule.alarms.sort_by(|a, b| a.time.cmp(&b.time));
        self.schedule.save();
        self.refresh_system_warnings();
        self.editing = false;
        self.status = "Alarm disimpan.".to_string();
    }

    fn copy_sound_to_app(&self, path: &str) -> String {
        copy_sound_into_dir(path, std::path::Path::new("data/sounds"))
    }

    pub fn backup_schedule(&mut self) {
        let default_name = format!(
            "bel-sekolah-backup-{}.json",
            Local::now().format("%Y%m%d-%H%M")
        );
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Jadwal JSON", &["json"])
            .set_file_name(&default_name)
            .save_file()
        else {
            return;
        };
        match self.schedule.export_to(&path) {
            Ok(()) => {
                self.status = "Backup jadwal tersimpan.".to_string();
                self.push_log(&format!("Backup jadwal disimpan ke '{}'.", path.display()));
            }
            Err(e) => {
                self.status = format!("Backup gagal: {e}");
                self.push_log(&format!("PERINGATAN: backup jadwal gagal: {e}"));
            }
        }
    }

    pub fn restore_schedule(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Jadwal JSON", &["json"])
            .pick_file()
        else {
            return;
        };
        match Schedule::import_from(&path) {
            Ok(mut restored) => {
                let safety_path = Schedule::pre_restore_backup_path();
                let _ = self.schedule.export_to(&safety_path);

                restored.alarms.sort_by(|a, b| a.time.cmp(&b.time));
                let count = restored.alarms.len();
                self.schedule = restored;
                self.schedule.save();
                self.refresh_system_warnings();
                self.editing = false;
                self.status = format!("Jadwal dipulihkan ({count} alarm).");
                let fname = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("backup.json");
                self.push_log(&format!("Jadwal di-restore dari '{fname}' ({count} alarm)."));
            }
            Err(e) => {
                self.status = format!("Restore gagal: {e}");
                self.push_log(&format!("PERINGATAN: restore jadwal gagal: {e}"));
            }
        }
    }

    pub fn apply_selected_template(&mut self) {
        match Template::load_preset(self.selected_template) {
            Ok(mut tpl) => {
                let safety_path = Schedule::pre_template_backup_path();
                let _ = self.schedule.export_to(&safety_path);

                tpl.schedule.alarms.sort_by(|a, b| a.time.cmp(&b.time));
                let count = tpl.schedule.alarms.len();
                let active_count = tpl.schedule.alarms.iter().filter(|a| a.enabled).count();
                self.schedule = tpl.schedule;
                self.schedule.save();
                self.refresh_system_warnings();
                self.editing = false;
                self.status = format!("Template '{}' diterapkan.", tpl.name);
                self.push_log(&format!(
                    "Template '{}' diterapkan ({active_count}/{count} alarm aktif).",
                    tpl.name
                ));
            }
            Err(e) => {
                self.status = format!("Gagal memuat template: {e}");
                self.push_log(&format!("PERINGATAN: gagal memuat template: {e}"));
            }
        }
    }

    pub fn save_current_to_template(&mut self) {
        match Template::save_preset(self.selected_template, &self.schedule) {
            Ok(name) => {
                self.status = format!("Jadwal aktif disimpan ke template '{name}'.");
                self.push_log(&format!("Jadwal aktif disimpan ke template '{name}'."));
            }
            Err(e) => {
                self.status = format!("Gagal menyimpan template: {e}");
                self.push_log(&format!("PERINGATAN: gagal menyimpan template: {e}"));
            }
        }
    }

    pub fn save_special_date(&mut self) {
        let Some(parsed) = parse_special_date_input(&self.special_date_input) else {
            self.status = "Format tanggal harus DD-MM-YYYY, contoh 25-12-2026.".to_string();
            return;
        };
        // Simpan kanonis YYYY-MM-DD agar kompatibel dengan special_dates.json & scheduler.
        let iso = parsed.format("%Y-%m-%d").to_string();
        let display_id = parsed.format("%d-%m-%Y").to_string();
        let template = if self.special_mode_input == SpecialDateMode::Template {
            TEMPLATE_PRESETS
                .get(self.special_template_input)
                .map(|&(slug, _)| slug.to_string())
                .unwrap_or_else(|| "ujian".to_string())
        } else {
            String::new()
        };
        let entry = SpecialDate {
            date: iso,
            mode: self.special_mode_input.clone(),
            template,
            note: self.special_note_input.trim().to_string(),
        };
        let summary = entry.summary();
        self.special_dates.upsert(entry);
        self.special_dates.save();
        self.special_note_input.clear();
        self.status = format!("Tanggal khusus {display_id} disimpan ({summary}).");
        self.push_log(&format!("Tanggal khusus {display_id} disimpan: {summary}."));
    }

    /// Dialog konfirmasi Material Design 3 sebelum menghapus alarm atau tanggal khusus.
    fn draw_delete_confirm_dialog(&mut self, ctx: &egui::Context, tokens: &PaletteTokens) {
        let Some(target) = self.pending_delete.clone() else {
            return;
        };
        let (title, body, detail) = match &target {
            PendingDelete::Alarm { name, time, .. } => (
                "Hapus Alarm?",
                format!("Yakin ingin menghapus alarm '{name}' ({time})?"),
                "Alarm yang dihapus tidak bisa dibatalkan kecuali lewat file Backup.",
            ),
            PendingDelete::SpecialDate {
                display, summary, ..
            } => (
                "Hapus Tanggal Khusus?",
                format!("Yakin ingin menghapus aturan pada {display} ({summary})?"),
                "Setelah dihapus, tanggal tersebut akan kembali mengikuti jadwal rutin.",
            ),
        };

        let mut confirm = false;
        let mut cancel = false;

        let dialog_frame = Frame::new()
            .fill(tokens.surface_container_low)
            .stroke(Stroke::new(1.0_f32, tokens.outline_variant))
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(22))
            .shadow(ctx.style().visuals.window_shadow);

        egui::Window::new("delete_confirm_modal")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .order(Order::Foreground)
            .frame(dialog_frame)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                let w = 360.0;
                ui.set_min_width(w);
                ui.set_max_width(w);

                ui.horizontal(|ui| {
                    ui.set_width(w);
                    ui.label(
                        RichText::new(title)
                            .size(17.5)
                            .strong()
                            .color(tokens.on_surface),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_sized([28.0, 28.0], theme::row_pill_button("×", false, false, tokens))
                            .on_hover_text("Batal (Esc)")
                            .clicked()
                        {
                            cancel = true;
                        }
                    });
                });

                ui.add_space(10.0);
                theme::paint_hairline(ui, tokens.outline_variant);
                ui.add_space(12.0);

                ui.label(RichText::new(body).size(13.5).strong().color(tokens.on_surface));
                ui.add_space(6.0);
                ui.label(
                    RichText::new(detail)
                        .size(12.0)
                        .color(tokens.on_surface_variant),
                );

                ui.add_space(16.0);
                theme::paint_hairline(ui, tokens.outline_variant);
                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    ui.set_width(w);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                theme::emergency_button("Ya, Hapus", tokens)
                                    .min_size(Vec2::new(100.0, 34.0)),
                            )
                            .clicked()
                        {
                            confirm = true;
                        }
                        if ui
                            .add(
                                theme::secondary_button("Batal", tokens)
                                    .min_size(Vec2::new(78.0, 34.0)),
                            )
                            .clicked()
                        {
                            cancel = true;
                        }
                    });
                });
            });

        if cancel {
            self.pending_delete = None;
        } else if confirm {
            self.pending_delete = None;
            match target {
                PendingDelete::Alarm { id, name, time } => {
                    self.schedule.alarms.retain(|a| a.id != id);
                    self.schedule.save();
                    self.refresh_system_warnings();
                    self.status = format!("Alarm '{name}' dihapus.");
                    self.push_log(&format!("Alarm '{name}' ({time}) dihapus."));
                }
                PendingDelete::SpecialDate {
                    date_iso, display, ..
                } => {
                    self.special_dates.remove_date(&date_iso);
                    self.special_dates.save();
                    self.status = format!("Tanggal khusus {display} dihapus.");
                    self.push_log(&format!("Tanggal khusus {display} dihapus."));
                }
            }
        }
    }

    pub fn open_pin_dialog(&mut self, setup: bool) {
        self.pin_dialog_open = true;
        self.pin_dialog_setup = setup;
        self.pin_focus_requested = true;
        self.pin_input_current.clear();
        self.pin_input_new.clear();
        self.pin_input_confirm.clear();
        self.pin_error.clear();
    }

    fn draw_pin_dialog(&mut self, ctx: &egui::Context, tokens: &PaletteTokens) {
        let title = if self.pin_dialog_setup {
            if self.pin_config.is_set() {
                "Ubah / Hapus PIN"
            } else {
                "Atur PIN Pengaturan"
            }
        } else {
            "Buka Kunci Pengaturan"
        };

        let mut submit_unlock = false;
        let mut submit_save = false;
        let mut submit_remove = false;
        let mut cancel = false;

        let dialog_frame = Frame::new()
            .fill(tokens.surface_container_low)
            .stroke(Stroke::new(1.0_f32, tokens.outline_variant))
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(22))
            .shadow(ctx.style().visuals.window_shadow);

        egui::Window::new("pin_modal")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .order(Order::Foreground)
            .frame(dialog_frame)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                let w = 330.0;
                ui.set_min_width(w);
                ui.set_max_width(w);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(title)
                            .size(17.5)
                            .strong()
                            .color(tokens.on_surface),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(theme::row_pill_button("×", false, false, tokens))
                            .on_hover_text("Tutup (Esc)")
                            .clicked()
                        {
                            cancel = true;
                        }
                    });
                });
                ui.add_space(10.0);
                theme::paint_hairline(ui, tokens.outline_variant);
                ui.add_space(10.0);

                if !self.pin_dialog_setup {
                    ui.label(
                        RichText::new("Masukkan PIN untuk membuka ubah jadwal:")
                            .size(12.5)
                            .color(tokens.on_surface_variant),
                    );
                    ui.add_space(6.0);
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.pin_input_current)
                            .password(true)
                            .hint_text("Masukkan PIN...")
                            .desired_width(w),
                    );
                    if self.pin_focus_requested {
                        resp.request_focus();
                        self.pin_focus_requested = false;
                    }
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        submit_unlock = true;
                    }
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    theme::filled_button("Buka Kunci", tokens)
                                        .min_size(Vec2::new(98.0, 32.0)),
                                )
                                .clicked()
                            {
                                submit_unlock = true;
                            }
                            if ui
                                .add(
                                    theme::secondary_button("Batal", tokens)
                                        .min_size(Vec2::new(70.0, 32.0)),
                                )
                                .clicked()
                            {
                                cancel = true;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Lupa PIN? Hapus file data/pin.json lalu buka ulang aplikasi.")
                            .size(11.5)
                            .color(tokens.on_surface_variant),
                    );
                } else {
                    if self.pin_config.is_set() {
                        ui.label(RichText::new("PIN saat ini").size(12.5).strong());
                        ui.add_space(2.0);
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.pin_input_current)
                                .password(true)
                                .desired_width(w),
                        );
                        if self.pin_focus_requested {
                            resp.request_focus();
                            self.pin_focus_requested = false;
                        }
                        ui.add_space(8.0);
                    }
                    ui.label(RichText::new("PIN baru (minimal 4 karakter)").size(12.5).strong());
                    ui.add_space(2.0);
                    let resp_new = ui.add(
                        egui::TextEdit::singleline(&mut self.pin_input_new)
                            .password(true)
                            .desired_width(w),
                    );
                    if self.pin_focus_requested {
                        resp_new.request_focus();
                        self.pin_focus_requested = false;
                    }
                    ui.add_space(8.0);
                    ui.label(RichText::new("Ulangi PIN baru").size(12.5).strong());
                    ui.add_space(2.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.pin_input_confirm)
                            .password(true)
                            .desired_width(w),
                    );
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if self.pin_config.is_set()
                            && ui
                                .add(theme::row_pill_button("Hapus PIN", true, false, tokens))
                                .clicked()
                        {
                            submit_remove = true;
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    theme::filled_button("Simpan PIN", tokens)
                                        .min_size(Vec2::new(96.0, 32.0)),
                                )
                                .clicked()
                            {
                                submit_save = true;
                            }
                            if ui
                                .add(
                                    theme::secondary_button("Batal", tokens)
                                        .min_size(Vec2::new(70.0, 32.0)),
                                )
                                .clicked()
                            {
                                cancel = true;
                            }
                        });
                    });
                }

                if !self.pin_error.is_empty() {
                    ui.add_space(8.0);
                    ui.label(RichText::new(&self.pin_error).color(tokens.error).strong());
                }
            });

        if cancel {
            self.pin_dialog_open = false;
            return;
        }
        if submit_unlock {
            if self.pin_config.verify(self.pin_input_current.trim()) {
                self.pin_locked = false;
                self.pin_dialog_open = false;
                self.pin_input_current.clear();
                self.pin_error.clear();
                self.status = "Pengaturan dibuka.".to_string();
                self.push_log("Pengaturan dibuka dengan PIN.");
            } else {
                self.pin_error = "PIN salah.".to_string();
                self.pin_input_current.clear();
                self.pin_focus_requested = true;
            }
            return;
        }
        if submit_remove {
            if !self.pin_config.verify(self.pin_input_current.trim()) {
                self.pin_error = "Masukkan PIN saat ini yang benar untuk menghapus PIN.".to_string();
                return;
            }
            self.pin_config.clear();
            match self.pin_config.save() {
                Ok(()) => {
                    self.pin_locked = false;
                    self.pin_dialog_open = false;
                    self.status = "Kunci PIN dihapus.".to_string();
                    self.push_log("Kunci PIN dihapus.");
                }
                Err(e) => self.pin_error = e,
            }
            return;
        }
        if submit_save {
            if self.pin_config.is_set() && !self.pin_config.verify(self.pin_input_current.trim()) {
                self.pin_error = "PIN saat ini salah.".to_string();
                return;
            }
            if self.pin_input_new.trim() != self.pin_input_confirm.trim() {
                self.pin_error = "Konfirmasi PIN baru tidak cocok.".to_string();
                return;
            }
            match self.pin_config.set_pin(&self.pin_input_new) {
                Ok(()) => match self.pin_config.save() {
                    Ok(()) => {
                        self.pin_locked = false;
                        self.pin_dialog_open = false;
                        self.status =
                            "PIN disimpan. Klik 'Kunci Pengaturan' untuk mengunci.".to_string();
                        self.push_log("PIN pengaturan disimpan.");
                    }
                    Err(e) => self.pin_error = e,
                },
                Err(e) => self.pin_error = e,
            }
        }
    }
}

/// Gambar latar redup (scrim) di belakang modal Material 3 agar fokus visual jelas.
fn draw_modal_scrim(ctx: &egui::Context, tokens: &PaletteTokens) {
    let screen = ctx.screen_rect();
    let alpha = if tokens.dark_mode { 135 } else { 75 };
    egui::Area::new(egui::Id::new("modal_scrim"))
        .order(Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter()
                .rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(alpha));
        });
}

/// Baris ringkas kunci-nilai dengan lebar kolom label terkunci presisi agar tidak menempel ke nilai.
fn dashboard_info_row(
    ui: &mut egui::Ui,
    label: &str,
    value: &str,
    value_color: Color32,
    value_size: f32,
    pad_y: f32,
    tokens: &PaletteTokens,
) {
    ui.add_space(pad_y);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let label_w = 104.0;
        let row_h = (value_size + 6.0).max(17.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(label_w, row_h), egui::Sense::hover());
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        child.set_clip_rect(rect.intersect(ui.clip_rect()));
        child.label(
            RichText::new(label)
                .size((value_size - 0.5).max(11.0))
                .color(tokens.on_surface_variant),
        );
        ui.add_space(10.0);
        ui.label(RichText::new(value).size(value_size).color(value_color));
    });
    ui.add_space(pad_y);
}

/// Sel tabel dengan lebar & tinggi eksak terkunci ke pixel + garis pemisah kolom vertikal.
fn table_cell(
    ui: &mut egui::Ui,
    width: f32,
    height: f32,
    align: Align,
    draw_right_divider: bool,
    tokens: &PaletteTokens,
    content: impl FnOnce(&mut egui::Ui),
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let inner = rect.shrink2(Vec2::new(8.0, 0.0));
    let layout = match align {
        Align::Min => Layout::left_to_right(Align::Center),
        Align::Center => Layout::centered_and_justified(egui::Direction::LeftToRight),
        Align::Max => Layout::right_to_left(Align::Center),
    };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(layout));
    child.set_clip_rect(inner.intersect(ui.clip_rect()));
    content(&mut child);

    if draw_right_divider {
        ui.painter().line_segment(
            [
                Pos2::new(rect.right(), rect.top()),
                Pos2::new(rect.right(), rect.bottom()),
            ],
            Stroke::new(1.0_f32, tokens.row_rule),
        );
    }
}

/// Baris bagian Pengaturan 2 kolom dengan lebar kartu kanan terkunci seragam di seluruh halaman.
fn settings_section(
    ui: &mut egui::Ui,
    total_w: f32,
    tokens: &PaletteTokens,
    title: &str,
    description: &str,
    summary: Option<&str>,
    panel_body: impl FnOnce(&mut egui::Ui, f32),
) {
    let label_w = (total_w * 0.32).clamp(195.0, 240.0);
    let gap = 18.0;
    let panel_w = (total_w - label_w - gap).max(300.0);
    let inner_w = (panel_w - 32.0).max(260.0);

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;

        ui.vertical(|ui| {
            ui.set_min_width(label_w);
            ui.set_max_width(label_w);
            ui.add_space(4.0);
            ui.label(
                RichText::new(title)
                    .size(14.5)
                    .strong()
                    .color(tokens.on_surface),
            );
            ui.add_space(3.0);
            ui.label(
                RichText::new(description)
                    .size(12.0)
                    .color(tokens.on_surface_variant),
            );
            if let Some(s) = summary {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(s)
                        .size(11.5)
                        .strong()
                        .color(tokens.primary),
                );
            }
        });

        ui.add_space(gap);

        ui.vertical(|ui| {
            ui.set_min_width(panel_w);
            ui.set_max_width(panel_w);
            theme::tonal_card_frame(tokens, 12)
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.set_min_width(inner_w);
                    ui.set_max_width(inner_w);
                    panel_body(ui, inner_w);
                });
        });
    });
}

fn is_error_status(status: &str) -> bool {
    status.starts_with("Gagal")
        || status.starts_with("Backup gagal")
        || status.starts_with("Restore gagal")
        || status.starts_with("Jam harus")
        || status.starts_with("Format tanggal")
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        text.to_string()
    } else {
        let cut: String = text.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{cut}…")
    }
}

/// Tampilkan hanya nama file suara (dipotong bila terlalu panjang).
fn short_sound_label(path: &str, max_chars: usize) -> String {
    let name = std::path::Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path);
    truncate_chars(name, max_chars)
}

/// Filter pencarian tabel alarm (case-insensitive pada nama, jam, hari, dan nama file suara).
fn alarm_matches_query(alarm: &Alarm, query: &str) -> bool {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return true;
    }
    alarm.name.to_ascii_lowercase().contains(&q)
        || alarm.time.to_ascii_lowercase().contains(&q)
        || alarm.days.label().to_ascii_lowercase().contains(&q)
        || alarm.sound.to_ascii_lowercase().contains(&q)
}

/// Format otomatis input jam saat mengetik:
/// - `2234` -> `22:34`, `223` -> `22:3`, `22.34` -> `22:34`
/// - `22:` (saat backspace dari `22:3`) -> `22` agar backspace tidak pernah terjebak
/// - `7:30` tetap dijaga saat mengetik dan dinormalisasi ke `07:30` saat disimpan.
fn format_time_input(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some((h_part, m_part)) = trimmed.split_once(':').or_else(|| trimmed.split_once('.')) {
        let h_digits: String = h_part.chars().filter(|c| c.is_ascii_digit()).take(2).collect();
        let m_digits: String = m_part.chars().filter(|c| c.is_ascii_digit()).take(2).collect();
        if h_digits.len() == 1 && !m_digits.is_empty() {
            return format!("{h_digits}:{m_digits}");
        }
        if h_digits.len() == 1 && m_digits.is_empty() && trimmed.ends_with([':', '.']) {
            return format!("{h_digits}:");
        }
    }

    let digits: String = trimmed.chars().filter(|c| c.is_ascii_digit()).take(4).collect();
    match digits.len() {
        0..=2 => digits,
        _ => format!("{}:{}", &digits[..2], &digits[2..]),
    }
}

/// Normalisasi input jam ke `"HH:MM"` 24 jam yang valid (menerima `"2234"`, `"22:34"`, `"7:30"`, `"22.34"`).
fn normalize_time_str(raw: &str) -> Option<String> {
    let formatted = format_time_input(raw);
    let (h_str, m_str) = formatted.split_once(':')?;
    if h_str.is_empty() || m_str.len() != 2 {
        return None;
    }
    let h: u32 = h_str.parse().ok()?;
    let m: u32 = m_str.parse().ok()?;
    if h < 24 && m < 60 {
        Some(format!("{h:02}:{m:02}"))
    } else {
        None
    }
}

/// Parsing input tanggal khusus format Indonesia (`DD-MM-YYYY`, `DD/MM/YYYY`) atau fallback ISO (`YYYY-MM-DD`).
fn parse_special_date_input(raw: &str) -> Option<NaiveDate> {
    let s = raw.trim();
    NaiveDate::parse_from_str(s, "%d-%m-%Y")
        .or_else(|_| NaiveDate::parse_from_str(s, "%d/%m/%Y"))
        .or_else(|_| NaiveDate::parse_from_str(s, "%Y-%m-%d"))
        .ok()
}

/// Format tanggal lengkap Bahasa Indonesia, contoh `"Sabtu, 28 November 2026"`.
fn format_tanggal_id(dt: &DateTime<Local>) -> String {
    format_naive_date_id(dt.date_naive())
}

fn format_naive_date_id(d: NaiveDate) -> String {
    let hari = hari_id(d.weekday());
    let bulan = match d.month() {
        1 => "Januari",
        2 => "Februari",
        3 => "Maret",
        4 => "April",
        5 => "Mei",
        6 => "Juni",
        7 => "Juli",
        8 => "Agustus",
        9 => "September",
        10 => "Oktober",
        11 => "November",
        12 => "Desember",
        _ => "",
    };
    format!("{hari}, {:02} {bulan} {}", d.day(), d.year())
}

/// Format tanggal ringkas Bahasa Indonesia, contoh `"Sabtu, 28 Nov 2026"`.
fn format_tanggal_ringkas_id(dt: &DateTime<Local>) -> String {
    format_naive_date_ringkas_id(dt.date_naive())
}

fn format_naive_date_ringkas_id(d: NaiveDate) -> String {
    let hari = hari_id(d.weekday());
    let bulan = match d.month() {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "Mei",
        6 => "Jun",
        7 => "Jul",
        8 => "Agu",
        9 => "Sep",
        10 => "Okt",
        11 => "Nov",
        12 => "Des",
        _ => "",
    };
    format!("{hari}, {:02} {bulan} {}", d.day(), d.year())
}

fn hari_id(w: Weekday) -> &'static str {
    match w {
        Weekday::Mon => "Senin",
        Weekday::Tue => "Selasa",
        Weekday::Wed => "Rabu",
        Weekday::Thu => "Kamis",
        Weekday::Fri => "Jumat",
        Weekday::Sat => "Sabtu",
        Weekday::Sun => "Minggu",
    }
}

/// Format hitung mundur detik ke `"HH:MM:SS"` atau `"X hari HH:MM:SS"`.
fn format_countdown(total_secs: i64) -> String {
    let secs = total_secs.max(0);
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let hours = rem / 3_600;
    let mins = (rem % 3_600) / 60;
    let s = rem % 60;
    if days > 0 {
        format!("{days} hari {hours:02}:{mins:02}:{s:02}")
    } else {
        format!("{hours:02}:{mins:02}:{s:02}")
    }
}

/// Salin file audio pilihan ke folder `data/sounds/` aplikasi (lewati hanya jika
/// path sumber memang sudah merujuk file yang sama di folder tujuan).
fn copy_sound_into_dir(path: &str, dest_dir: &std::path::Path) -> String {
    if path.trim().is_empty() {
        return String::new();
    }
    let src = std::path::Path::new(path);
    let Some(name) = src.file_name() else {
        return path.to_string();
    };
    let _ = std::fs::create_dir_all(dest_dir);
    let dest = dest_dir.join(name);
    if let (Ok(src_canon), Ok(dest_canon)) = (std::fs::canonicalize(src), std::fs::canonicalize(&dest))
    {
        if src_canon == dest_canon {
            return dest.to_string_lossy().to_string();
        }
    }
    match std::fs::copy(src, &dest) {
        Ok(_) => dest.to_string_lossy().to_string(),
        Err(_) => path.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_filter_matches_name_time_days_case_insensitively() {
        let alarm = Alarm {
            id: 1,
            time: "08:00".to_string(),
            days: Days::Custom(vec![0]),
            name: "UPACARA".to_string(),
            sound: "data/sounds/upacara.mp3".to_string(),
            volume: 1.0,
            warning_minutes: 5,
            enabled: true,
        };
        assert!(alarm_matches_query(&alarm, ""));
        assert!(alarm_matches_query(&alarm, "upac"));
        assert!(alarm_matches_query(&alarm, "08:00"));
        assert!(alarm_matches_query(&alarm, "sen"));
        assert!(!alarm_matches_query(&alarm, "pulang"));
    }

    #[test]
    fn countdown_formats_hours_and_days_cleanly() {
        assert_eq!(format_countdown(-5), "00:00:00");
        assert_eq!(format_countdown(0), "00:00:00");
        assert_eq!(format_countdown(299), "00:04:59");
        assert_eq!(format_countdown(3661), "01:01:01");
        assert_eq!(format_countdown(90061), "1 hari 01:01:01");
    }

    #[test]
    fn indonesian_special_date_parser_and_formatter_work() {
        let d = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();
        assert_eq!(parse_special_date_input("28-11-2026"), Some(d));
        assert_eq!(parse_special_date_input("28/11/2026"), Some(d));
        assert_eq!(parse_special_date_input("2026-11-28"), Some(d));
        assert_eq!(parse_special_date_input("99-99-2026"), None);
        assert_eq!(format_naive_date_id(d), "Sabtu, 28 November 2026");
        assert_eq!(format_naive_date_ringkas_id(d), "Sabtu, 28 Nov 2026");
    }

    #[test]
    fn time_input_auto_formats_digits_and_handles_backspace_and_normalize() {
        assert_eq!(format_time_input("2"), "2");
        assert_eq!(format_time_input("22"), "22");
        assert_eq!(format_time_input("223"), "22:3");
        assert_eq!(format_time_input("2234"), "22:34");
        assert_eq!(format_time_input("223456"), "22:34");
        assert_eq!(format_time_input("22.34"), "22:34");
        assert_eq!(format_time_input("22:"), "22");
        assert_eq!(format_time_input("7:30"), "7:30");

        assert_eq!(normalize_time_str("2234").as_deref(), Some("22:34"));
        assert_eq!(normalize_time_str("7:30").as_deref(), Some("07:30"));
        assert_eq!(normalize_time_str("07.05").as_deref(), Some("07:05"));
        assert_eq!(normalize_time_str("24:00"), None);
        assert_eq!(normalize_time_str("12:60"), None);
        assert_eq!(normalize_time_str("22:3"), None);
    }

    #[test]
    fn copy_sound_copies_assets_sounds_into_app_data_dir() {
        let base = std::env::temp_dir().join(format!("bel_sound_copy_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let src_dir = base.join("assets").join("sounds");
        let dest_dir = base.join("app").join("data").join("sounds");
        std::fs::create_dir_all(&src_dir).unwrap();
        let src_file = src_dir.join("azan-mecca.mp3");
        std::fs::write(&src_file, b"mp3data").unwrap();

        let copied = copy_sound_into_dir(&src_file.to_string_lossy(), &dest_dir);
        let expected = dest_dir.join("azan-mecca.mp3");
        assert_eq!(copied, expected.to_string_lossy());
        assert!(expected.exists(), "file dari assets/sounds harus disalin ke data/sounds");

        // Memilih file yang sudah berada di data/sounds tidak boleh gagal menimpa dirinya sendiri.
        let same = copy_sound_into_dir(&copied, &dest_dir);
        assert_eq!(same, expected.to_string_lossy());
        assert_eq!(std::fs::read(&expected).unwrap(), b"mp3data");

        let _ = std::fs::remove_dir_all(&base);
    }
}
