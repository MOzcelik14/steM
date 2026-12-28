//! Menu bar implementation

use crate::app::StemApp;

pub fn render_menu_bar(app: &mut StemApp, ui: &mut egui::Ui) {
    egui::MenuBar::new().ui(ui, |ui| {
        // App brand display with icon
        let texture = app.logo_texture.get_or_insert_with(|| {
            let icon_rgba = include_bytes!("../../../../assets/icon.rgba");
            let color_image = egui::ColorImage::from_rgba_unmultiplied([256, 256], icon_rgba);
            ui.ctx()
                .load_texture("stem_logo", color_image, egui::TextureOptions::LINEAR)
        });
        ui.image((texture.id(), egui::vec2(16.0, 16.0)));
        ui.label(
            egui::RichText::new(stem_i18n::APP_DISPLAY_NAME)
                .strong()
                .size(13.0)
                .color(egui::Color32::from_rgb(100, 190, 255)),
        );
        ui.add_space(4.0);
        ui.separator();

        // ------------------ File Menu ------------------
        ui.menu_button(app.i18n.t("menu-file"), |ui| {
            if ui
                .button(format!("{} (Ctrl+N)", app.i18n.t("menu-file-new")))
                .clicked()
            {
                app.action_new_project();
                ui.close();
            }
            ui.menu_button(app.i18n.t("menu-new-from-template"), |ui| {
                use stem_core::project::ProjectTemplate;
                if ui.button(app.i18n.t("template-empty")).clicked() {
                    app.action_new_project_from_template(ProjectTemplate::Empty);
                    ui.close();
                }
                if ui
                    .button(app.i18n.t("template-podcast-two-hosts"))
                    .clicked()
                {
                    app.action_new_project_from_template(ProjectTemplate::PodcastTwoHosts);
                    ui.close();
                }
                if ui.button(app.i18n.t("template-voiceover")).clicked() {
                    app.action_new_project_from_template(ProjectTemplate::Voiceover);
                    ui.close();
                }
                if ui.button(app.i18n.t("template-music-production")).clicked() {
                    app.action_new_project_from_template(ProjectTemplate::MusicProduction);
                    ui.close();
                }
                if ui.button(app.i18n.t("template-vocal-backing")).clicked() {
                    app.action_new_project_from_template(ProjectTemplate::VocalAndBacking);
                    ui.close();
                }
                if ui
                    .button(app.i18n.t("template-audio-restoration"))
                    .clicked()
                {
                    app.action_new_project_from_template(ProjectTemplate::AudioRestoration);
                    ui.close();
                }
            });
            if ui.button(app.i18n.t("menu-welcome-screen")).clicked() {
                app.action_stop();
                app.view_mode = crate::state::AppViewMode::Welcome;
                ui.close();
            }
            if ui.button(app.i18n.t("menu-file-load-demo")).clicked() {
                app.action_load_demo();
                ui.close();
            }
            if ui
                .button(format!("{} (Ctrl+O)", app.i18n.t("menu-file-open")))
                .clicked()
            {
                app.action_open_project();
                ui.close();
            }
            if ui
                .button(format!("{} (Ctrl+S)", app.i18n.t("menu-file-save")))
                .clicked()
            {
                app.action_save_project();
                ui.close();
            }
            if ui.button(app.i18n.t("menu-file-save-as")).clicked() {
                app.action_save_project_as();
                ui.close();
            }
            if ui
                .button(app.i18n.t("menu-file-collect-all-save"))
                .clicked()
            {
                app.action_collect_all_and_save();
                ui.close();
            }
            ui.separator();
            if ui.button(app.i18n.t("menu-file-import-audio")).clicked() {
                app.action_import_audio();
                ui.close();
            }
            if ui.button(app.i18n.t("menu-file-open-waveform")).clicked() {
                app.action_open_file_in_waveform_editor();
                ui.close();
            }
            if ui
                .button(format!("{} (Ctrl+E)", app.i18n.t("menu-file-export")))
                .clicked()
            {
                app.show_export_dialog = true;
                ui.close();
            }
            if ui.button(app.i18n.t("dialog-batch-export-title")).clicked() {
                app.batch_export_state.show = true;
                ui.close();
            }
            ui.separator();
            if ui.button(app.i18n.t("menu-file-preferences")).clicked() {
                app.show_preferences_dialog = true;
                ui.close();
            }
            ui.separator();
            if ui.button(app.i18n.t("menu-file-exit")).clicked() {
                if app.has_unsaved_changes() {
                    app.show_unsaved_close_dialog = true;
                } else {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
                ui.close();
            }
        });

        // ------------------ Edit Menu ------------------
        ui.menu_button(app.i18n.t("menu-edit"), |ui| {
            if app.view_mode == crate::state::AppViewMode::Waveform {
                let has_doc = app.waveform_state.document.is_some();
                let has_sel = app.waveform_state.selection.is_some();
                let can_undo = app.waveform_state.history.can_undo();
                let can_redo = app.waveform_state.history.can_redo();

                if ui
                    .add_enabled(
                        has_doc && can_undo,
                        egui::Button::new(format!("{} (Ctrl+Z)", app.i18n.t("menu-edit-undo"))),
                    )
                    .clicked()
                {
                    app.action_waveform_undo();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        has_doc && can_redo,
                        egui::Button::new(format!("{} (Ctrl+Y)", app.i18n.t("menu-edit-redo"))),
                    )
                    .clicked()
                {
                    app.action_waveform_redo();
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(
                        has_doc && has_sel,
                        egui::Button::new(format!("{} (Ctrl+X)", app.i18n.t("waveform-btn-cut"))),
                    )
                    .clicked()
                {
                    app.action_waveform_cut();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        has_doc && has_sel,
                        egui::Button::new(format!("{} (Ctrl+C)", app.i18n.t("waveform-btn-copy"))),
                    )
                    .clicked()
                {
                    app.action_waveform_copy();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        has_doc && app.clipboard.is_some(),
                        egui::Button::new(format!("{} (Ctrl+V)", app.i18n.t("waveform-btn-paste"))),
                    )
                    .clicked()
                {
                    app.action_waveform_paste();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        has_doc && has_sel,
                        egui::Button::new(format!("{} (Del)", app.i18n.t("waveform-btn-delete"))),
                    )
                    .clicked()
                {
                    app.action_waveform_delete();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        has_doc && has_sel,
                        egui::Button::new(format!("{} (Ctrl+T)", app.i18n.t("waveform-btn-trim"))),
                    )
                    .clicked()
                {
                    app.action_waveform_trim();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        has_doc,
                        egui::Button::new(format!(
                            "{} (Ctrl+I)",
                            app.i18n.t("waveform-btn-silence")
                        )),
                    )
                    .clicked()
                {
                    app.action_waveform_insert_silence();
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(
                        has_doc,
                        egui::Button::new(app.i18n.t("waveform-btn-fade-in")),
                    )
                    .clicked()
                {
                    app.action_waveform_fade_in(stem_core::waveform::FadeCurve::SCurve);
                    ui.close();
                }
                if ui
                    .add_enabled(
                        has_doc,
                        egui::Button::new(app.i18n.t("waveform-btn-fade-out")),
                    )
                    .clicked()
                {
                    app.action_waveform_fade_out(stem_core::waveform::FadeCurve::SCurve);
                    ui.close();
                }
            } else {
                let can_undo = app.history.can_undo();
                if ui
                    .add_enabled(
                        can_undo,
                        egui::Button::new(format!("{} (Ctrl+Z)", app.i18n.t("menu-edit-undo"))),
                    )
                    .clicked()
                {
                    app.action_undo();
                    ui.close();
                }
                let can_redo = app.history.can_redo();
                if ui
                    .add_enabled(
                        can_redo,
                        egui::Button::new(format!("{} (Ctrl+Y)", app.i18n.t("menu-edit-redo"))),
                    )
                    .clicked()
                {
                    app.action_redo();
                    ui.close();
                }
                ui.separator();
                let has_clip = app.timeline_state.selected_clip_id.is_some();
                let has_sel = app.timeline_state.time_selection.is_some();
                if ui
                    .add_enabled(
                        has_clip || has_sel,
                        egui::Button::new(format!("{} (Ctrl+X)", app.i18n.t("waveform-btn-cut"))),
                    )
                    .clicked()
                {
                    app.action_cut_selected_clip();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        has_clip || has_sel,
                        egui::Button::new(format!("{} (Ctrl+C)", app.i18n.t("waveform-btn-copy"))),
                    )
                    .clicked()
                {
                    app.action_copy_selected_clip();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        app.timeline_state.timeline_clip_clipboard.is_some(),
                        egui::Button::new(format!("{} (Ctrl+V)", app.i18n.t("waveform-btn-paste"))),
                    )
                    .clicked()
                {
                    app.action_paste_clip();
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(
                        has_clip,
                        egui::Button::new(format!("{} (S)", app.i18n.t("menu-edit-split"))),
                    )
                    .clicked()
                {
                    app.action_split_selected_clip();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        has_clip || has_sel,
                        egui::Button::new(format!("{} (Del)", app.i18n.t("menu-edit-delete"))),
                    )
                    .clicked()
                {
                    app.action_delete_timeline_selection_or_clip();
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(
                        has_clip || has_sel,
                        egui::Button::new(format!(
                            "{} (500ms)",
                            app.i18n.t("waveform-btn-fade-in")
                        )),
                    )
                    .clicked()
                {
                    app.action_fade_in_selected_clip(500.0);
                    ui.close();
                }
                if ui
                    .add_enabled(
                        has_clip || has_sel,
                        egui::Button::new(format!(
                            "{} (500ms)",
                            app.i18n.t("waveform-btn-fade-out")
                        )),
                    )
                    .clicked()
                {
                    app.action_fade_out_selected_clip(500.0);
                    ui.close();
                }
                ui.separator();
                let has_sel = app.timeline_state.time_selection.is_some();
                ui.menu_button(app.i18n.t("edit-selection-submenu"), |ui| {
                    if ui
                        .add_enabled(
                            has_sel,
                            egui::Button::new(app.i18n.t("action-ripple-delete-selection")),
                        )
                        .clicked()
                    {
                        app.action_ripple_delete_selection();
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            has_sel,
                            egui::Button::new(app.i18n.t("action-silence-selection")),
                        )
                        .clicked()
                    {
                        app.action_silence_selection();
                        ui.close();
                    }
                    if ui.button(app.i18n.t("action-strip-silence")).clicked() {
                        app.action_strip_silence_selected();
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            has_sel,
                            egui::Button::new(app.i18n.t("action-split-at-selection")),
                        )
                        .clicked()
                    {
                        app.action_split_at_selection();
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            has_sel,
                            egui::Button::new(app.i18n.t("action-export-selection")),
                        )
                        .clicked()
                    {
                        if let Some((s, e)) = app.timeline_state.time_selection {
                            app.export_settings.range = stem_audio::ExportRange::TimeRange {
                                start_frame: s.min(e),
                                end_frame: s.max(e),
                            };
                            app.show_export_dialog = true;
                        }
                        ui.close();
                    }
                });
            }
            ui.separator();
            if ui.button(app.i18n.t("dialog-keybindings-title")).clicked() {
                app.keybindings_state.show = true;
                ui.close();
            }
        });

        // ------------------ View Menu ------------------
        ui.menu_button(app.i18n.t("menu-view"), |ui| {
            if ui
                .button(format!("{} (1)", app.i18n.t("view-mode-multitrack")))
                .clicked()
            {
                app.action_switch_to_multitrack();
                ui.close();
            }
            if ui
                .button(format!("{} (2)", app.i18n.t("view-mode-waveform")))
                .clicked()
            {
                app.action_switch_to_waveform();
                ui.close();
            }
            ui.separator();
            if ui.button(app.i18n.t("menu-view-zoom-in")).clicked() {
                if app.view_mode == crate::state::AppViewMode::Waveform {
                    app.waveform_state.pixels_per_second =
                        (app.waveform_state.pixels_per_second * 1.25).min(5000.0);
                } else {
                    app.timeline_state.pixels_per_second =
                        (app.timeline_state.pixels_per_second * 1.25).min(500.0);
                }
                ui.close();
            }
            if ui.button(app.i18n.t("menu-view-zoom-out")).clicked() {
                if app.view_mode == crate::state::AppViewMode::Waveform {
                    app.waveform_state.pixels_per_second =
                        (app.waveform_state.pixels_per_second * 0.8).max(5.0);
                } else {
                    app.timeline_state.pixels_per_second =
                        (app.timeline_state.pixels_per_second * 0.8).max(5.0);
                }
                ui.close();
            }
            if ui.button(app.i18n.t("menu-view-reset-zoom")).clicked() {
                if app.view_mode == crate::state::AppViewMode::Waveform {
                    app.waveform_state.pixels_per_second = 120.0;
                } else {
                    app.timeline_state.pixels_per_second = 60.0;
                }
                ui.close();
            }
            ui.separator();
            let mut mixer_open = app.show_mixer_panel;
            if ui
                .checkbox(&mut mixer_open, app.i18n.t("menu-view-toggle-mixer"))
                .clicked()
            {
                app.show_mixer_panel = mixer_open;
            }
            let mut spec_open = app.show_spectrogram_panel;
            if ui
                .checkbox(&mut spec_open, app.i18n.t("menu-view-toggle-spectrogram"))
                .clicked()
            {
                app.show_spectrogram_panel = spec_open;
            }
            let mut hist_open = app.show_history_panel;
            if ui
                .checkbox(&mut hist_open, app.i18n.t("menu-view-toggle-history"))
                .clicked()
            {
                app.show_history_panel = hist_open;
            }
        });

        // ------------------ Track Menu ------------------
        ui.menu_button(app.i18n.t("menu-track"), |ui| {
            if ui.button(app.i18n.t("menu-track-add-audio")).clicked() {
                let track_num = app.project.tracks.len() + 1;
                let track_name = app
                    .i18n
                    .t_arg("track-default-name", "number", track_num as i64);
                app.action_add_track(track_name);
                ui.close();
            }
            if let Some(track_id) = app.timeline_state.selected_track_id {
                if ui.button(app.i18n.t("menu-track-delete")).clicked() {
                    app.action_delete_track(track_id);
                    ui.close();
                }
            }
            ui.separator();
            if ui.button("Plugin Browser (VST3 / LV2)...").clicked() {
                app.plugin_browser_state.show = true;
                ui.close();
            }
            if ui.button("AI Stem Separation (Demucs)...").clicked() {
                app.stem_separation_state.show = true;
                ui.close();
            }
        });

        // ------------------ Markers Menu ------------------
        ui.menu_button(app.i18n.t("marker-title"), |ui| {
            if ui
                .button(format!("{} (M)", app.i18n.t("marker-add")))
                .clicked()
            {
                app.action_drop_marker(None);
                ui.close();
            }
            if ui
                .button(format!("{} (Shift+M)", app.i18n.t("marker-add-named")))
                .clicked()
            {
                let frame = app.telemetry.playhead_frame;
                let count = app.project.markers.len() + 1;
                app.named_marker_state
                    .open_for_new(frame, format!("Marker {}", count));
                ui.close();
            }
            ui.separator();
            if ui
                .button(format!("{} ([)", app.i18n.t("marker-prev")))
                .clicked()
            {
                app.action_jump_prev_marker();
                ui.close();
            }
            if ui
                .button(format!("{} (])", app.i18n.t("marker-next")))
                .clicked()
            {
                app.action_jump_next_marker();
                ui.close();
            }
            ui.separator();
            if ui.button(app.i18n.t("marker-list")).clicked() {
                app.marker_list_state.show = true;
                ui.close();
            }
        });

        // ------------------ Cleanup Menu ------------------
        ui.menu_button(app.i18n.t("menu-cleanup"), |ui| {
            let has_clip_target = app.timeline_state.selected_clip_id.is_some();
            let has_doc = app.waveform_state.document.is_some() || has_clip_target;
            let has_sel = app.waveform_state.selection.is_some()
                || app.timeline_state.time_selection.is_some();

            if ui
                .add_enabled(
                    has_doc && (has_sel || has_clip_target),
                    egui::Button::new(app.i18n.t("menu-cleanup-capture-noise")),
                )
                .clicked()
            {
                app.ensure_selected_clip_loaded_in_place();
                app.action_capture_noise_profile();
                ui.close();
            }

            if ui
                .add_enabled(
                    has_doc,
                    egui::Button::new(app.i18n.t("menu-cleanup-noise-reduction")),
                )
                .clicked()
            {
                app.ensure_selected_clip_loaded_in_place();
                app.noise_reduction_state.show = true;
                ui.close();
            }

            ui.separator();

            if ui
                .add_enabled(
                    has_doc,
                    egui::Button::new(app.i18n.t("menu-cleanup-click-remover")),
                )
                .clicked()
            {
                app.ensure_selected_clip_loaded_in_place();
                app.click_remover_state.show = true;
                ui.close();
            }
        });

        // ------------------ Analysis Menu ------------------
        ui.menu_button(app.i18n.t("menu-analysis"), |ui| {
            if ui.button(app.i18n.t("menu-analysis-loudness")).clicked() {
                app.action_open_loudness_report();
                ui.close();
            }

            let mut spec_open = app.show_spectrogram_panel;
            if ui
                .checkbox(&mut spec_open, app.i18n.t("menu-analysis-spectrogram"))
                .clicked()
            {
                app.show_spectrogram_panel = spec_open;
            }
        });

        // ------------------ Help Menu ------------------
        ui.menu_button(app.i18n.t("menu-help"), |ui| {
            if ui.button(app.i18n.t("menu-help-about")).clicked() {
                app.show_about_dialog = true;
                ui.close();
            }
        });
    });
}
