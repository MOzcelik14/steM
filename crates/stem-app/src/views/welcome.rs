//! Professional Welcome Screen / Audio Production Hub for steM.

use crate::app::StemApp;
use crate::state::RecentProjectEntry;
use eframe::egui::{
    self, Align, Color32, CornerRadius, CursorIcon, Frame, Layout, Margin, Pos2, Rect, RichText,
    Sense, Stroke, Vec2,
};
use stem_core::project::ProjectTemplate;
use stem_i18n::Locale;

const BG_PRIMARY: Color32 = Color32::from_rgb(15, 17, 22);
const SURFACE_CARD: Color32 = Color32::from_rgb(21, 24, 31);
const SURFACE_CARD_HOVER: Color32 = Color32::from_rgb(27, 31, 41);
const SURFACE_SUBTLE: Color32 = Color32::from_rgb(18, 21, 27);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(36, 41, 52);
const BORDER_ACCENT: Color32 = Color32::from_rgb(66, 138, 198);
const ACCENT_CYAN: Color32 = Color32::from_rgb(88, 178, 236);
const ACCENT_BLUE_BTN: Color32 = Color32::from_rgb(30, 96, 154);
const ACCENT_BLUE_BTN_HOVER: Color32 = Color32::from_rgb(42, 122, 190);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(232, 236, 244);
const TEXT_SECONDARY: Color32 = Color32::from_rgb(142, 150, 168);
const TEXT_MUTED: Color32 = Color32::from_rgb(98, 106, 124);
const STATUS_OK: Color32 = Color32::from_rgb(76, 212, 154);
const STATUS_WARN: Color32 = Color32::from_rgb(224, 168, 80);

struct TemplateCardSpec {
    template: ProjectTemplate,
    title_key: &'static str,
    desc_key: &'static str,
    badge_key: &'static str,
}

const WELCOME_TEMPLATES: [TemplateCardSpec; 4] = [
    TemplateCardSpec {
        template: ProjectTemplate::Empty,
        title_key: "template-empty",
        desc_key: "welcome-tpl-empty-desc",
        badge_key: "welcome-tpl-empty-badge",
    },
    TemplateCardSpec {
        template: ProjectTemplate::PodcastTwoHosts,
        title_key: "template-podcast-two-hosts",
        desc_key: "welcome-tpl-podcast-desc",
        badge_key: "welcome-tpl-podcast-badge",
    },
    TemplateCardSpec {
        template: ProjectTemplate::Voiceover,
        title_key: "template-voiceover",
        desc_key: "welcome-tpl-voiceover-desc",
        badge_key: "welcome-tpl-voiceover-badge",
    },
    TemplateCardSpec {
        template: ProjectTemplate::MusicProduction,
        title_key: "template-music-production",
        desc_key: "welcome-tpl-music-desc",
        badge_key: "welcome-tpl-music-badge",
    },
];

/// Renders the Welcome Screen / Audio Production Hub inside the central panel.
pub fn render_welcome_screen(app: &mut StemApp, ui: &mut egui::Ui) {
    let available = ui.available_rect_before_wrap();
    ui.painter().rect_filled(available, 0.0, BG_PRIMARY);

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let max_width = 1080.0_f32.min((ui.available_width() - 48.0).max(320.0));
            let side_pad = ((ui.available_width() - max_width) * 0.5).max(24.0);

            ui.add_space(24.0);
            ui.horizontal(|ui| {
                ui.add_space(side_pad);
                ui.allocate_ui_with_layout(
                    Vec2::new(max_width, ui.available_height()),
                    Layout::top_down(Align::Min),
                    |ui| {
                        render_header(app, ui);
                        ui.add_space(20.0);
                        render_hero_and_actions(app, ui, max_width);
                        ui.add_space(24.0);

                        if let Some(notice) = app.welcome_notice.clone() {
                            render_notice_banner(app, ui, &notice);
                            ui.add_space(16.0);
                        }

                        if max_width >= 820.0 {
                            let left_w = (max_width * 0.56).floor();
                            let gap = 24.0;
                            let right_w = (max_width - left_w - gap).max(260.0);

                            ui.horizontal_top(|ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(left_w);
                                    render_templates_section(app, ui, left_w);
                                });
                                ui.add_space(gap);
                                ui.vertical(|ui| {
                                    ui.set_width(right_w);
                                    render_recent_projects_section(app, ui, right_w);
                                    ui.add_space(18.0);
                                    render_studio_info_section(app, ui, right_w);
                                });
                            });
                        } else {
                            render_templates_section(app, ui, max_width);
                            ui.add_space(20.0);
                            render_recent_projects_section(app, ui, max_width);
                            ui.add_space(18.0);
                            render_studio_info_section(app, ui, max_width);
                        }

                        ui.add_space(28.0);
                    },
                );
            });
        });
}

fn render_header(app: &mut StemApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let texture = app.logo_texture.get_or_insert_with(|| {
            let icon_rgba = include_bytes!("../../../../assets/icon.rgba");
            let color_image = egui::ColorImage::from_rgba_unmultiplied([256, 256], icon_rgba);
            ui.ctx()
                .load_texture("stem_logo", color_image, egui::TextureOptions::LINEAR)
        });
        ui.image((texture.id(), Vec2::splat(28.0)));
        ui.add_space(8.0);

        ui.label(
            RichText::new(stem_i18n::APP_DISPLAY_NAME)
                .strong()
                .size(21.0)
                .color(TEXT_PRIMARY),
        );
        ui.add_space(6.0);

        Frame::new()
            .fill(SURFACE_CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Margin::symmetric(8, 3))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                        .monospace()
                        .size(11.0)
                        .color(ACCENT_CYAN),
                );
            });

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let settings_btn = egui::Button::new(
                RichText::new(app.i18n.t("dialog-preferences-title"))
                    .size(12.0)
                    .color(TEXT_PRIMARY),
            )
            .fill(SURFACE_CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(5))
            .min_size(Vec2::new(84.0, 28.0));

            if ui.add(settings_btn).clicked() {
                app.show_preferences_dialog = true;
            }

            ui.add_space(8.0);

            Frame::new()
                .fill(SURFACE_CARD)
                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                .corner_radius(CornerRadius::same(5))
                .inner_margin(Margin::symmetric(3, 2))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let current = app.i18n.current_locale();
                        for loc in Locale::ALL {
                            let selected = current == *loc;
                            let label = match loc {
                                Locale::En => "EN",
                                Locale::Tr => "TR",
                            };
                            let btn = egui::Button::new(
                                RichText::new(label).size(11.0).strong().color(if selected {
                                    TEXT_PRIMARY
                                } else {
                                    TEXT_SECONDARY
                                }),
                            )
                            .fill(if selected {
                                ACCENT_BLUE_BTN
                            } else {
                                Color32::TRANSPARENT
                            })
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(3))
                            .min_size(Vec2::new(30.0, 22.0));

                            if ui.add(btn).clicked() {
                                app.i18n.set_locale(*loc);
                            }
                        }
                    });
                });
        });
    });
}

fn render_hero_and_actions(app: &mut StemApp, ui: &mut egui::Ui, width: f32) {
    let hero_frame = Frame::new()
        .fill(SURFACE_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(24, 22));

    let resp = hero_frame.show(ui, |ui| {
        ui.set_width((width - 48.0).max(200.0));

        // Subtle audio-inspired waveform backdrop on the right side of the hero panel
        let hero_rect = ui.max_rect();
        if hero_rect.width() > 540.0 {
            let wave_rect = Rect::from_min_max(
                Pos2::new(hero_rect.right() - 280.0, hero_rect.top() + 2.0),
                Pos2::new(hero_rect.right() - 4.0, hero_rect.top() + 72.0),
            );
            paint_subtle_waveform(ui.painter(), wave_rect);
        }

        ui.label(
            RichText::new(app.i18n.t("welcome-title"))
                .size(26.0)
                .strong()
                .color(TEXT_PRIMARY),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(app.i18n.t("welcome-subtitle"))
                .size(13.5)
                .color(TEXT_SECONDARY),
        );
        ui.add_space(18.0);

        ui.horizontal_wrapped(|ui| {
            let new_btn = egui::Button::new(
                RichText::new(format!("+  {}", app.i18n.t("welcome-action-new")))
                    .size(13.5)
                    .strong()
                    .color(Color32::WHITE),
            )
            .fill(ACCENT_BLUE_BTN)
            .stroke(Stroke::new(1.0_f32, BORDER_ACCENT))
            .corner_radius(CornerRadius::same(6))
            .min_size(Vec2::new(158.0, 38.0));

            if ui
                .add(new_btn)
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
            {
                app.action_new_project();
            }

            ui.add_space(10.0);

            let open_btn = egui::Button::new(
                RichText::new(app.i18n.t("welcome-action-open"))
                    .size(13.0)
                    .color(TEXT_PRIMARY),
            )
            .fill(SURFACE_CARD_HOVER)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(6))
            .min_size(Vec2::new(172.0, 38.0));

            if ui
                .add(open_btn)
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
            {
                app.action_open_project();
            }

            ui.add_space(10.0);

            let import_btn = egui::Button::new(
                RichText::new(app.i18n.t("welcome-action-import"))
                    .size(13.0)
                    .color(TEXT_PRIMARY),
            )
            .fill(SURFACE_CARD_HOVER)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(6))
            .min_size(Vec2::new(148.0, 38.0));

            if ui
                .add(import_btn)
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
            {
                app.action_import_audio();
            }
        });
    });

    if resp.response.hovered() {
        let _ = ACCENT_BLUE_BTN_HOVER;
    }
}

fn paint_subtle_waveform(painter: &egui::Painter, rect: Rect) {
    let center_y = rect.center().y;
    let half_h = rect.height() * 0.42;
    let bar_count = 44usize;
    let step = rect.width() / bar_count as f32;

    // Baseline ruler
    painter.line_segment(
        [
            Pos2::new(rect.left(), center_y),
            Pos2::new(rect.right(), center_y),
        ],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(88, 178, 236, 26)),
    );

    for i in 0..bar_count {
        let t = i as f32 / bar_count as f32;
        let env = (t * std::f32::consts::PI).sin().powf(0.75);
        let mod_a = (t * 19.0).sin().abs();
        let mod_b = (t * 7.3 + 1.1).cos().abs();
        let amp = (0.18 + 0.82 * (0.6 * mod_a + 0.4 * mod_b)) * env;
        let bar_h = (amp * half_h).max(2.0);
        let x = rect.left() + (i as f32 + 0.5) * step;
        let alpha = (24.0 + 44.0 * env) as u8;
        painter.line_segment(
            [
                Pos2::new(x, center_y - bar_h),
                Pos2::new(x, center_y + bar_h),
            ],
            Stroke::new(
                2.0_f32,
                Color32::from_rgba_unmultiplied(88, 178, 236, alpha),
            ),
        );
    }
}

fn render_notice_banner(app: &mut StemApp, ui: &mut egui::Ui, notice: &str) {
    Frame::new()
        .fill(Color32::from_rgb(38, 28, 22))
        .stroke(Stroke::new(1.0_f32, STATUS_WARN))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(notice).size(12.5).color(STATUS_WARN));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.small_button("×").clicked() {
                        app.welcome_notice = None;
                    }
                });
            });
        });
}

fn render_templates_section(app: &mut StemApp, ui: &mut egui::Ui, width: f32) {
    ui.label(
        RichText::new(app.i18n.t("welcome-templates-heading"))
            .size(14.5)
            .strong()
            .color(TEXT_PRIMARY),
    );
    ui.add_space(4.0);
    ui.label(
        RichText::new(app.i18n.t("welcome-templates-subheading"))
            .size(12.0)
            .color(TEXT_SECONDARY),
    );
    ui.add_space(12.0);

    let two_cols = width >= 460.0;
    let card_gap = 12.0;
    let card_w = if two_cols {
        ((width - card_gap) * 0.5).floor()
    } else {
        width
    };
    let card_h = 124.0;

    let mut chosen: Option<ProjectTemplate> = None;

    if two_cols {
        for row in WELCOME_TEMPLATES.chunks(2) {
            ui.horizontal_top(|ui| {
                for (col_idx, spec) in row.iter().enumerate() {
                    if col_idx > 0 {
                        ui.add_space(card_gap);
                    }
                    if render_template_card(app, ui, spec, Vec2::new(card_w, card_h)) {
                        chosen = Some(spec.template);
                    }
                }
            });
            ui.add_space(card_gap);
        }
    } else {
        for spec in &WELCOME_TEMPLATES {
            if render_template_card(app, ui, spec, Vec2::new(card_w, card_h)) {
                chosen = Some(spec.template);
            }
            ui.add_space(card_gap);
        }
    }

    if let Some(tpl) = chosen {
        app.action_new_project_from_template(tpl);
    }
}

fn render_template_card(
    app: &StemApp,
    ui: &mut egui::Ui,
    spec: &TemplateCardSpec,
    size: Vec2,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hovered = response.hovered();
    let fill = if hovered {
        SURFACE_CARD_HOVER
    } else {
        SURFACE_CARD
    };
    let stroke = if hovered {
        Stroke::new(1.0_f32, BORDER_ACCENT)
    } else {
        Stroke::new(1.0_f32, BORDER_SUBTLE)
    };

    ui.painter().rect(
        rect,
        CornerRadius::same(7),
        fill,
        stroke,
        egui::StrokeKind::Inside,
    );

    // Subtle left accent stripe
    let stripe = Rect::from_min_max(
        Pos2::new(rect.left() + 1.0, rect.top() + 12.0),
        Pos2::new(rect.left() + 4.0, rect.bottom() - 12.0),
    );
    ui.painter().rect_filled(
        stripe,
        CornerRadius::same(2),
        if hovered {
            ACCENT_CYAN
        } else {
            Color32::from_rgba_unmultiplied(88, 178, 236, 95)
        },
    );

    let inner = rect.shrink2(Vec2::new(16.0, 14.0));
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.set_clip_rect(inner);
            ui.set_width(inner.width());
            ui.label(
                RichText::new(app.i18n.t(spec.badge_key))
                    .monospace()
                    .size(10.5)
                    .color(ACCENT_CYAN),
            );
            ui.add_space(5.0);
            ui.label(
                RichText::new(app.i18n.t(spec.title_key))
                    .size(14.5)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(5.0);
            ui.add(
                egui::Label::new(
                    RichText::new(app.i18n.t(spec.desc_key))
                        .size(11.5)
                        .color(TEXT_SECONDARY),
                )
                .wrap(),
            );
        },
    );

    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    response.clicked()
}

fn render_recent_projects_section(app: &mut StemApp, ui: &mut egui::Ui, width: f32) {
    ui.horizontal(|ui| {
        ui.set_width(width);
        ui.label(
            RichText::new(app.i18n.t("welcome-recent-heading"))
                .size(14.5)
                .strong()
                .color(TEXT_PRIMARY),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let has_entries = !app.recent_projects.entries.is_empty();
            let clear_btn = egui::Button::new(
                RichText::new(app.i18n.t("welcome-recent-clear"))
                    .size(11.5)
                    .color(if has_entries {
                        TEXT_SECONDARY
                    } else {
                        TEXT_MUTED
                    }),
            )
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(4));

            if ui.add_enabled(has_entries, clear_btn).clicked() {
                app.recent_projects.clear();
            }
        });
    });
    ui.add_space(10.0);

    Frame::new()
        .fill(SURFACE_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width((width - 24.0).max(200.0));
            if app.recent_projects.entries.is_empty() {
                ui.add_space(14.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(app.i18n.t("welcome-recent-empty-title"))
                            .size(13.0)
                            .strong()
                            .color(TEXT_SECONDARY),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(app.i18n.t("welcome-recent-empty-desc"))
                            .size(11.5)
                            .color(TEXT_MUTED),
                    );
                });
                ui.add_space(14.0);
                return;
            }

            let query = app.recent_search_query.trim().to_ascii_lowercase();
            ui.add(
                egui::TextEdit::singleline(&mut app.recent_search_query)
                    .hint_text(app.i18n.t("welcome-recent-search-placeholder"))
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(8.0);

            let entries: Vec<RecentProjectEntry> = app
                .recent_projects
                .entries
                .iter()
                .filter(|entry| {
                    if query.is_empty() {
                        true
                    } else {
                        entry.name.to_ascii_lowercase().contains(&query)
                            || entry
                                .path
                                .display()
                                .to_string()
                                .to_ascii_lowercase()
                                .contains(&query)
                    }
                })
                .cloned()
                .collect();

            if entries.is_empty() {
                ui.add_space(10.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(app.i18n.t("welcome-recent-no-match"))
                            .size(12.0)
                            .color(TEXT_MUTED),
                    );
                });
                ui.add_space(10.0);
                return;
            }

            let mut open_target: Option<std::path::PathBuf> = None;
            let mut pin_target: Option<std::path::PathBuf> = None;
            let mut remove_target: Option<std::path::PathBuf> = None;

            for (idx, entry) in entries.iter().enumerate() {
                if idx > 0 {
                    ui.add_space(6.0);
                }
                let exists = entry.path.is_file();
                let row_frame = Frame::new()
                    .fill(SURFACE_SUBTLE)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(10, 8));

                row_frame.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let text_w = (ui.available_width() - 56.0).max(110.0);
                        let item_resp = ui
                            .allocate_ui_with_layout(
                                Vec2::new(text_w, 0.0),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    ui.horizontal(|ui| {
                                        if entry.pinned {
                                            ui.label(
                                                RichText::new("★").size(11.5).color(ACCENT_CYAN),
                                            );
                                        }
                                        ui.label(
                                            RichText::new(&entry.name).size(13.0).strong().color(
                                                if exists { TEXT_PRIMARY } else { TEXT_SECONDARY },
                                            ),
                                        );
                                        if !exists {
                                            ui.label(
                                                RichText::new(format!(
                                                    "• {}",
                                                    app.i18n.t("welcome-recent-missing-badge")
                                                ))
                                                .size(10.5)
                                                .color(STATUS_WARN),
                                            );
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format_unix_timestamp(
                                                entry.last_modified_unix_secs,
                                            ))
                                            .monospace()
                                            .size(10.5)
                                            .color(ACCENT_CYAN),
                                        );
                                        ui.label(RichText::new("•").size(10.5).color(TEXT_MUTED));
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(entry.path.display().to_string())
                                                    .size(11.0)
                                                    .color(TEXT_MUTED),
                                            )
                                            .truncate(),
                                        );
                                    });
                                },
                            )
                            .response
                            .interact(Sense::click());

                        if item_resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if item_resp.clicked() {
                            open_target = Some(entry.path.clone());
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("×").size(12.0).color(TEXT_MUTED),
                                    )
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE),
                                )
                                .on_hover_text(app.i18n.t("welcome-recent-remove"))
                                .clicked()
                            {
                                remove_target = Some(entry.path.clone());
                            }
                            let pin_glyph = if entry.pinned { "★" } else { "☆" };
                            let pin_color = if entry.pinned {
                                ACCENT_CYAN
                            } else {
                                TEXT_MUTED
                            };
                            let pin_tip = if entry.pinned {
                                app.i18n.t("welcome-recent-unpin")
                            } else {
                                app.i18n.t("welcome-recent-pin")
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(pin_glyph).size(12.0).color(pin_color),
                                    )
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE),
                                )
                                .on_hover_text(pin_tip)
                                .clicked()
                            {
                                pin_target = Some(entry.path.clone());
                            }
                        });
                    });
                });
            }

            if let Some(path) = pin_target {
                app.recent_projects.toggle_pin(&path);
            }
            if let Some(path) = remove_target {
                app.recent_projects.remove(&path);
            }
            if let Some(path) = open_target {
                app.open_project_path(path);
            }
        });
}

fn render_studio_info_section(app: &StemApp, ui: &mut egui::Ui, width: f32) {
    ui.label(
        RichText::new(app.i18n.t("welcome-studio-heading"))
            .size(14.5)
            .strong()
            .color(TEXT_PRIMARY),
    );
    ui.add_space(10.0);

    Frame::new()
        .fill(SURFACE_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width((width - 28.0).max(200.0));

            let engine_ready = app.audio_engine.is_some();
            let status_color = if engine_ready { STATUS_OK } else { STATUS_WARN };
            let status_label = if engine_ready {
                app.i18n.t("welcome-studio-engine-ready")
            } else {
                app.i18n.t("welcome-studio-engine-unavailable")
            };

            ui.horizontal(|ui| {
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                ui.painter()
                    .circle_filled(dot_rect.center(), 4.0, status_color);
                ui.label(
                    RichText::new(status_label)
                        .size(12.5)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} Hz", app.active_sample_rate()))
                            .monospace()
                            .size(11.5)
                            .color(ACCENT_CYAN),
                    );
                });
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);

            let out_name = app
                .recording_state
                .selected_output_device
                .as_deref()
                .unwrap_or("—");
            let in_name = app
                .recording_state
                .selected_input_device
                .as_deref()
                .unwrap_or("—");

            render_info_row(
                ui,
                &format!(
                    "{} ({})",
                    app.i18n.t("welcome-studio-output"),
                    app.recording_state.available_output_devices.len()
                ),
                out_name,
            );
            ui.add_space(6.0);
            render_info_row(
                ui,
                &format!(
                    "{} ({})",
                    app.i18n.t("welcome-studio-input"),
                    app.recording_state.available_input_devices.len()
                ),
                in_name,
            );
        });
}

fn render_info_row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(11.5).color(TEXT_SECONDARY));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(
                egui::Label::new(RichText::new(value).size(11.5).color(TEXT_PRIMARY)).truncate(),
            );
        });
    });
}

/// Formats a UNIX timestamp (UTC) into `YYYY-MM-DD HH:MM`.
pub fn format_unix_timestamp(unix_secs: u64) -> String {
    if unix_secs == 0 {
        return "—".to_string();
    }
    let days = (unix_secs / 86_400) as i64;
    let secs_of_day = unix_secs % 86_400;
    let hour = secs_of_day / 3_600;
    let minute = (secs_of_day % 3_600) / 60;

    // Howard Hinnant's civil-from-days algorithm (UTC)
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };

    format!("{year:04}-{m:02}-{d:02} {hour:02}:{minute:02}")
}

#[cfg(test)]
mod tests {
    use super::format_unix_timestamp;

    #[test]
    fn test_format_unix_timestamp_utc() {
        assert_eq!(format_unix_timestamp(0), "—");
        assert_eq!(format_unix_timestamp(1_700_000_000), "2023-11-14 22:13");
    }
}
