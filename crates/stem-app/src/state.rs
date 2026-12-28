//! Timeline view state, selection, and interactive drag operations

use stem_audio::DecodedAudio;
use stem_core::peaks::PeakPyramid;
use stem_core::waveform::{WaveformDocument, WaveformHistory};
use stem_dsp::{LoudnessResult, NoiseProfile};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppViewMode {
    Welcome,
    Multitrack,
    Waveform,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaveformDragOp {
    Selecting { anchor_frame: u64 },
    DragLeftEdge,
    DragRightEdge,
    ScrubPlayhead,
}

#[derive(Debug, Clone)]
pub struct WaveformViewState {
    pub pixels_per_second: f32,
    pub scroll_x: f32,
    pub selection: Option<(u64, u64)>,
    pub snap_to_zero_crossing: bool,
    pub loop_selection: bool,
    pub drag_op: Option<WaveformDragOp>,
    pub document: Option<WaveformDocument>,
    pub history: WaveformHistory,
    pub active_source_id: Option<Uuid>,
    pub active_clip_info: Option<(Uuid, Uuid)>, // (clip_id, track_id)
    pub file_name: String,
    pub playhead_frame: u64,
    pub pyramid: Option<PeakPyramid>,
    pub cached_planar: Option<Vec<Vec<f32>>>,
    pub show_normalize_dialog: bool,
    pub normalize_target_db: f32,
}

impl Default for WaveformViewState {
    fn default() -> Self {
        Self {
            pixels_per_second: 120.0,
            scroll_x: 0.0,
            selection: None,
            snap_to_zero_crossing: false,
            loop_selection: false,
            drag_op: None,
            document: None,
            history: WaveformHistory::new(),
            active_source_id: None,
            active_clip_info: None,
            file_name: String::new(),
            playhead_frame: 0,
            pyramid: None,
            cached_planar: None,
            show_normalize_dialog: false,
            normalize_target_db: -0.1,
        }
    }
}

#[allow(dead_code)]
impl WaveformViewState {
    #[inline]
    pub fn frame_to_x(&self, frame: u64, sample_rate: u32) -> f32 {
        let sec = frame as f32 / sample_rate as f32;
        sec * self.pixels_per_second - self.scroll_x
    }

    #[inline]
    pub fn x_to_frame(&self, x: f32, sample_rate: u32) -> u64 {
        let total_x = (x + self.scroll_x).max(0.0);
        let sec = total_x / self.pixels_per_second;
        (sec * sample_rate as f32).round() as u64
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DragOp {
    MoveClip {
        clip_id: Uuid,
        track_id: Uuid,
        original_track_offset: u64,
        drag_start_x: f32,
    },
    TrimLeft {
        clip_id: Uuid,
        track_id: Uuid,
        orig_source_start: u64,
        orig_track_offset: u64,
        orig_length: u64,
        drag_start_x: f32,
    },
    TrimRight {
        clip_id: Uuid,
        track_id: Uuid,
        orig_length: u64,
        drag_start_x: f32,
    },
    FadeIn {
        clip_id: Uuid,
        track_id: Uuid,
        orig_fade_in: u64,
        drag_start_x: f32,
    },
    FadeOut {
        clip_id: Uuid,
        track_id: Uuid,
        orig_fade_out: u64,
        drag_start_x: f32,
    },
    SelectTimeRange {
        anchor_frame: u64,
    },
    DragSelectionLeft,
    DragSelectionRight,
    ScrubPlayhead,
    AdjustClipGain {
        clip_id: Uuid,
        track_id: Uuid,
        orig_gain_db: f32,
        drag_start_y: f32,
    },
    BoxSelect {
        start_pos: eframe::egui::Pos2,
        current_pos: eframe::egui::Pos2,
    },
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct TimelineViewState {
    /// Pixels per second along the time axis.
    pub pixels_per_second: f32,
    /// Horizontal scroll offset in pixels.
    pub scroll_x: f32,
    /// Vertical scroll offset in pixels.
    pub scroll_y: f32,
    /// Height in pixels for a single audio track.
    pub track_height: f32,
    /// Active drag operation.
    pub drag_op: Option<DragOp>,
    /// Selected time range across all tracks (start_frame, end_frame).
    pub time_selection: Option<(u64, u64)>,
    /// Selected track ID.
    pub selected_track_id: Option<Uuid>,
    /// Selected clip ID.
    pub selected_clip_id: Option<Uuid>,
    /// Multi-selected clip IDs (from Shift+Drag 2D marquee box selection).
    pub selected_clip_ids: std::collections::HashSet<Uuid>,
    /// Track whose automation lane is expanded.
    pub expanded_automation_track_id: Option<Uuid>,
    /// Active target parameter for expanded automation lane.
    pub active_automation_target: stem_core::project::AutomationTarget,
    /// Currently dragged automation point (track_id, point_idx).
    pub drag_automation_point: Option<(Uuid, usize)>,
    /// Snap-to-grid mode for timeline editing.
    pub snap_mode: stem_core::project::SnapGridMode,
    /// Automatically create equal-power S-curve crossfades when clips overlap.
    pub auto_crossfade: bool,
    /// Default curve type used when creating new automation breakpoints.
    pub automation_default_curve: stem_core::project::AutomationCurve,
    /// Clipboard holding copied automation points (frames relative to selection start).
    pub automation_clipboard: Vec<stem_core::project::AutomationPoint>,
    /// Clipboard holding a copied timeline clip for Multitrack Copy/Cut/Paste.
    pub timeline_clip_clipboard: Option<stem_core::project::Clip>,
}

impl Default for TimelineViewState {
    fn default() -> Self {
        Self {
            pixels_per_second: 60.0,
            scroll_x: 0.0,
            scroll_y: 0.0,
            track_height: 110.0,
            drag_op: None,
            time_selection: None,
            selected_track_id: None,
            selected_clip_id: None,
            selected_clip_ids: std::collections::HashSet::new(),
            expanded_automation_track_id: None,
            active_automation_target: stem_core::project::AutomationTarget::Volume,
            drag_automation_point: None,
            snap_mode: stem_core::project::SnapGridMode::Off,
            auto_crossfade: true,
            automation_default_curve: stem_core::project::AutomationCurve::Linear,
            automation_clipboard: Vec::new(),
            timeline_clip_clipboard: None,
        }
    }
}

#[allow(dead_code)]
impl TimelineViewState {
    #[inline]
    pub fn frame_to_x(&self, frame: u64, sample_rate: u32) -> f32 {
        let sec = frame as f32 / sample_rate as f32;
        sec * self.pixels_per_second - self.scroll_x
    }

    #[inline]
    pub fn x_to_frame(&self, x: f32, sample_rate: u32) -> u64 {
        let total_x = (x + self.scroll_x).max(0.0);
        let sec = total_x / self.pixels_per_second;
        (sec * sample_rate as f32).round() as u64
    }
}

/// Messages sent from background worker threads to the UI.
pub enum WorkerMessage {
    ImportComplete {
        decoded: Box<DecodedAudio>,
        pyramid: Box<PeakPyramid>,
        target_track_idx: Option<usize>,
        target_offset_frames: Option<u64>,
    },
    SourceReloaded {
        source_id: uuid::Uuid,
        channels: Vec<Vec<f32>>,
        pyramid: Box<PeakPyramid>,
    },
    ImportFailed(String),
    ExportProgress(f32),
    ExportFinished(Result<String, String>),
    BatchExportProgress(f32),
    BatchExportFinished(BatchExportSummary),
    StemSeparationProgress(f32),
    StemSeparationFinished {
        offset_frames: u64,
        result: Result<Vec<(stem_audio::StemKind, DecodedAudio, PeakPyramid)>, String>,
    },
}

#[derive(Debug, Clone)]
pub struct NoiseReductionDialogState {
    pub show: bool,
    pub reduction_db: f32,
    pub sensitivity: f32,
    pub noise_profile: Option<NoiseProfile>,
    pub status_message: Option<String>,
}

impl Default for NoiseReductionDialogState {
    fn default() -> Self {
        Self {
            show: false,
            reduction_db: 18.0,
            sensitivity: 1.2,
            noise_profile: None,
            status_message: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ClickRemoverDialogState {
    pub show: bool,
    pub sensitivity: f32,
    pub max_width: usize,
    pub status_message: Option<String>,
}

impl Default for ClickRemoverDialogState {
    fn default() -> Self {
        Self {
            show: false,
            sensitivity: 3.5,
            max_width: 32,
            status_message: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoudnessStandard {
    #[default]
    EbuR128, // Target: -23.0 LUFS
    Streaming,  // Target: -14.0 LUFS (Spotify / YouTube)
    AppleMusic, // Target: -16.0 LUFS
    AesTd1004,  // Target: -24.0 LUFS
}

impl LoudnessStandard {
    pub fn name(&self) -> &'static str {
        match self {
            Self::EbuR128 => "EBU R128 (-23 LUFS)",
            Self::Streaming => "Streaming / Spotify (-14 LUFS)",
            Self::AppleMusic => "Apple Music (-16 LUFS)",
            Self::AesTd1004 => "AES TD1004 (-24 LUFS)",
        }
    }

    pub fn target_lufs(&self) -> f32 {
        match self {
            Self::EbuR128 => -23.0,
            Self::Streaming => -14.0,
            Self::AppleMusic => -16.0,
            Self::AesTd1004 => -24.0,
        }
    }

    pub fn max_true_peak_dbfs(&self) -> f32 {
        -1.0
    }
}

#[derive(Debug, Clone)]
pub struct LoudnessReportDialogState {
    pub show: bool,
    pub standard: LoudnessStandard,
    pub result: Option<LoudnessResult>,
    pub true_peak_dbfs: f32,
    pub mastering_report: Option<stem_dsp::MasteringReport>,
    pub ab_reference_active: bool,
    pub reference_audio_path: Option<std::path::PathBuf>,
    pub reference_comparison: Option<stem_dsp::ReferenceComparison>,
}

impl Default for LoudnessReportDialogState {
    fn default() -> Self {
        Self {
            show: false,
            standard: LoudnessStandard::default(),
            result: None,
            true_peak_dbfs: -90.0,
            mastering_report: None,
            ab_reference_active: false,
            reference_audio_path: None,
            reference_comparison: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RecordingState {
    pub input_telemetry: stem_audio::InputTelemetry,
    pub count_in_active: bool,
    pub count_in_seconds_remaining: f32,
    pub count_in_total_seconds: f32,
    pub record_start_frame: u64,
    pub is_punching: bool,
    pub available_input_devices: Vec<String>,
    pub selected_input_device: Option<String>,
    pub available_output_devices: Vec<String>,
    pub selected_output_device: Option<String>,
    pub selected_sample_rate: u32,
    pub buffer_size_frames: Option<u32>,
    pub device_lost_warning: bool,
}

impl Default for RecordingState {
    fn default() -> Self {
        Self {
            input_telemetry: stem_audio::InputTelemetry::default(),
            count_in_active: false,
            count_in_seconds_remaining: 0.0,
            count_in_total_seconds: 0.0,
            record_start_frame: 0,
            is_punching: false,
            available_input_devices: Vec::new(),
            selected_input_device: None,
            available_output_devices: Vec::new(),
            selected_output_device: None,
            selected_sample_rate: 48000,
            buffer_size_frames: None,
            device_lost_warning: false,
        }
    }
}

// =========================================================================
// Phase F: Markers, Batch Export, Auto-Save, and Keybindings State
// =========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum AppAction {
    PlayPause,
    Stop,
    Record,
    SplitClip,
    DuplicateClip,
    DropMarker,
    NamedMarkerDialog,
    PrevMarker,
    NextMarker,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Delete,
    ZoomIn,
    ZoomOut,
    ToggleSpectrogram,
}

impl AppAction {
    pub fn all() -> &'static [AppAction] {
        &[
            AppAction::PlayPause,
            AppAction::Stop,
            AppAction::Record,
            AppAction::SplitClip,
            AppAction::DuplicateClip,
            AppAction::DropMarker,
            AppAction::NamedMarkerDialog,
            AppAction::PrevMarker,
            AppAction::NextMarker,
            AppAction::Undo,
            AppAction::Redo,
            AppAction::Cut,
            AppAction::Copy,
            AppAction::Paste,
            AppAction::Delete,
            AppAction::ZoomIn,
            AppAction::ZoomOut,
            AppAction::ToggleSpectrogram,
        ]
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::PlayPause => "Play / Pause",
            Self::Stop => "Stop",
            Self::Record => "Record",
            Self::SplitClip => "Split Clip",
            Self::DuplicateClip => "Duplicate Clip",
            Self::DropMarker => "Drop Marker",
            Self::NamedMarkerDialog => "Create Named Marker",
            Self::PrevMarker => "Jump to Previous Marker",
            Self::NextMarker => "Jump to Next Marker",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::Cut => "Cut",
            Self::Copy => "Copy",
            Self::Paste => "Paste",
            Self::Delete => "Delete",
            Self::ZoomIn => "Zoom In",
            Self::ZoomOut => "Zoom Out",
            Self::ToggleSpectrogram => "Toggle Spectrogram",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Shortcut {
    pub key: String,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

impl Shortcut {
    pub fn new(key: impl Into<String>, ctrl: bool, shift: bool, alt: bool) -> Self {
        Self {
            key: key.into(),
            ctrl,
            shift,
            alt,
        }
    }

    pub fn display_string(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        parts.push(self.key.as_str());
        parts.join("+")
    }

    pub fn matches(&self, input: &egui::InputState) -> bool {
        let ctrl_pressed = input.modifiers.command || input.modifiers.ctrl;
        if self.ctrl != ctrl_pressed {
            return false;
        }
        if self.shift != input.modifiers.shift {
            return false;
        }
        if self.alt != input.modifiers.alt {
            return false;
        }

        let key = match self.key.as_str() {
            "Space" => egui::Key::Space,
            "Escape" => egui::Key::Escape,
            "Enter" => egui::Key::Enter,
            "Tab" => egui::Key::Tab,
            "Delete" => egui::Key::Delete,
            "Backspace" => egui::Key::Backspace,
            "Home" => egui::Key::Home,
            "End" => egui::Key::End,
            "PageUp" => egui::Key::PageUp,
            "PageDown" => egui::Key::PageDown,
            "Up" => egui::Key::ArrowUp,
            "Down" => egui::Key::ArrowDown,
            "Left" => egui::Key::ArrowLeft,
            "Right" => egui::Key::ArrowRight,
            "[" => egui::Key::OpenBracket,
            "]" => egui::Key::CloseBracket,
            "Equals" => egui::Key::Equals,
            "Minus" => egui::Key::Minus,
            "," => egui::Key::Comma,
            "." => egui::Key::Period,
            "/" => egui::Key::Slash,
            ";" => egui::Key::Semicolon,
            "F1" => egui::Key::F1,
            "F2" => egui::Key::F2,
            "F3" => egui::Key::F3,
            "F4" => egui::Key::F4,
            "F5" => egui::Key::F5,
            "F6" => egui::Key::F6,
            "F7" => egui::Key::F7,
            "F8" => egui::Key::F8,
            "F9" => egui::Key::F9,
            "F10" => egui::Key::F10,
            "F11" => egui::Key::F11,
            "F12" => egui::Key::F12,
            "A" => egui::Key::A,
            "B" => egui::Key::B,
            "C" => egui::Key::C,
            "D" => egui::Key::D,
            "E" => egui::Key::E,
            "F" => egui::Key::F,
            "G" => egui::Key::G,
            "H" => egui::Key::H,
            "I" => egui::Key::I,
            "J" => egui::Key::J,
            "K" => egui::Key::K,
            "L" => egui::Key::L,
            "M" => egui::Key::M,
            "N" => egui::Key::N,
            "O" => egui::Key::O,
            "P" => egui::Key::P,
            "Q" => egui::Key::Q,
            "R" => egui::Key::R,
            "S" => egui::Key::S,
            "T" => egui::Key::T,
            "U" => egui::Key::U,
            "V" => egui::Key::V,
            "W" => egui::Key::W,
            "X" => egui::Key::X,
            "Y" => egui::Key::Y,
            "Z" => egui::Key::Z,
            "0" => egui::Key::Num0,
            "1" => egui::Key::Num1,
            "2" => egui::Key::Num2,
            "3" => egui::Key::Num3,
            "4" => egui::Key::Num4,
            "5" => egui::Key::Num5,
            "6" => egui::Key::Num6,
            "7" => egui::Key::Num7,
            "8" => egui::Key::Num8,
            "9" => egui::Key::Num9,
            _ => return false,
        };

        input.key_pressed(key)
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct KeyBindingMap {
    pub bindings: std::collections::HashMap<AppAction, Shortcut>,
}

impl Default for KeyBindingMap {
    fn default() -> Self {
        let mut bindings = std::collections::HashMap::new();
        bindings.insert(
            AppAction::PlayPause,
            Shortcut::new("Space", false, false, false),
        );
        bindings.insert(
            AppAction::Stop,
            Shortcut::new("Escape", false, false, false),
        );
        bindings.insert(AppAction::Record, Shortcut::new("R", false, false, false));
        bindings.insert(AppAction::SplitClip, Shortcut::new("K", true, false, false));
        bindings.insert(
            AppAction::DuplicateClip,
            Shortcut::new("D", true, false, false),
        );
        bindings.insert(
            AppAction::DropMarker,
            Shortcut::new("M", false, false, false),
        );
        bindings.insert(
            AppAction::NamedMarkerDialog,
            Shortcut::new("M", false, true, false),
        );
        bindings.insert(
            AppAction::PrevMarker,
            Shortcut::new("[", false, false, false),
        );
        bindings.insert(
            AppAction::NextMarker,
            Shortcut::new("]", false, false, false),
        );
        bindings.insert(AppAction::Undo, Shortcut::new("Z", true, false, false));
        bindings.insert(AppAction::Redo, Shortcut::new("Y", true, false, false));
        bindings.insert(AppAction::Cut, Shortcut::new("X", true, false, false));
        bindings.insert(AppAction::Copy, Shortcut::new("C", true, false, false));
        bindings.insert(AppAction::Paste, Shortcut::new("V", true, false, false));
        bindings.insert(
            AppAction::Delete,
            Shortcut::new("Delete", false, false, false),
        );
        bindings.insert(
            AppAction::ZoomIn,
            Shortcut::new("Equals", true, false, false),
        );
        bindings.insert(
            AppAction::ZoomOut,
            Shortcut::new("Minus", true, false, false),
        );
        bindings.insert(
            AppAction::ToggleSpectrogram,
            Shortcut::new("F12", false, false, false),
        );

        Self { bindings }
    }
}

impl KeyBindingMap {
    pub fn is_action_triggered(&self, action: AppAction, input: &egui::InputState) -> bool {
        self.bindings
            .get(&action)
            .map(|sc| sc.matches(input))
            .unwrap_or(false)
    }

    pub fn detect_conflicts(&self) -> Vec<(AppAction, AppAction, Shortcut)> {
        let mut conflicts = Vec::new();
        let items: Vec<(&AppAction, &Shortcut)> = self.bindings.iter().collect();
        for i in 0..items.len() {
            for j in (i + 1)..items.len() {
                if items[i].1 == items[j].1 {
                    conflicts.push((*items[i].0, *items[j].0, items[i].1.clone()));
                }
            }
        }
        conflicts
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn reset_to_defaults(&mut self) {
        *self = Self::default();
    }
}

#[derive(Debug, Clone)]
pub struct NamedMarkerDialogState {
    pub show: bool,
    pub marker_name: String,
    pub target_frame: u64,
    pub is_cd_track: bool,
    pub edit_marker_id: Option<uuid::Uuid>,
}

impl Default for NamedMarkerDialogState {
    fn default() -> Self {
        Self {
            show: false,
            marker_name: "Marker".to_string(),
            target_frame: 0,
            is_cd_track: false,
            edit_marker_id: None,
        }
    }
}

impl NamedMarkerDialogState {
    pub fn open_for_new(&mut self, frame: u64, default_name: String) {
        self.show = true;
        self.target_frame = frame;
        self.marker_name = default_name;
        self.is_cd_track = false;
        self.edit_marker_id = None;
    }

    pub fn open_for_edit(&mut self, marker: &stem_core::Marker) {
        self.show = true;
        self.target_frame = marker.frame;
        self.marker_name = marker.name.clone();
        self.is_cd_track = marker.is_cd_track;
        self.edit_marker_id = Some(marker.id);
    }
}

#[derive(Debug, Clone, Default)]
pub struct MarkerListDialogState {
    pub show: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchItemStatus {
    Succeeded,
    Skipped(String),
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct BatchExportItemOutcome {
    pub filename: String,
    pub status: BatchItemStatus,
}

#[derive(Debug, Clone, Default)]
pub struct BatchExportSummary {
    pub succeeded: usize,
    pub failed: usize,
    pub skipped: usize,
    pub cancelled: bool,
    pub items: Vec<BatchExportItemOutcome>,
}

#[derive(Debug, Clone)]
pub struct BatchExportDialogState {
    pub show: bool,
    pub export_stems: bool,
    pub export_marker_regions: bool,
    pub overwrite_existing: bool,
    pub filename_pattern: String,
    pub output_dir: std::path::PathBuf,
    pub format: stem_audio::ExportFormat,
    pub bit_depth: stem_audio::BitDepth,
    pub in_progress: bool,
    pub progress: f32,
    pub cancel_token: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    pub status_msg: Option<String>,
    pub summary: Option<BatchExportSummary>,
}

impl Default for BatchExportDialogState {
    fn default() -> Self {
        Self {
            show: false,
            export_stems: true,
            export_marker_regions: false,
            overwrite_existing: false,
            filename_pattern: "{project}_{track}_{index}".to_string(),
            output_dir: std::env::current_dir().unwrap_or_default(),
            format: stem_audio::ExportFormat::Wav,
            bit_depth: stem_audio::BitDepth::Bit24,
            in_progress: false,
            progress: 0.0,
            cancel_token: None,
            status_msg: None,
            summary: None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct KeybindingsDialogState {
    pub show: bool,
    pub filter: String,
}

#[derive(Debug, Clone, Default)]
pub struct RecoveryDialogState {
    pub show: bool,
    pub recovery_path: Option<std::path::PathBuf>,
    pub recovery_time_str: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PluginFormatFilter {
    #[default]
    All,
    Vst3,
    Lv2,
}

#[derive(Debug, Clone, Default)]
pub struct PluginBrowserDialogState {
    pub show: bool,
    pub search_query: String,
    pub format_filter: PluginFormatFilter,
    pub discovered: Vec<stem_audio::PluginDescriptor>,
    pub scanned_once: bool,
    pub target_track_idx: usize,
    pub status_msg: Option<String>,
}

#[derive(Debug, Clone)]
pub struct StemSeparationDialogState {
    pub show: bool,
    pub model: stem_audio::DemucsModel,
    pub quality: stem_audio::SeparationQuality,
    pub prefer_gpu: bool,
    pub replace_existing_stems: bool,
    pub source_idx: usize,
    pub in_progress: bool,
    pub progress: f32,
    pub cancel_token: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    pub demucs_available: Option<bool>,
    pub status_msg: Option<String>,
}

impl Default for StemSeparationDialogState {
    fn default() -> Self {
        Self {
            show: false,
            model: stem_audio::DemucsModel::Htdemucs,
            quality: stem_audio::SeparationQuality::Balanced,
            prefer_gpu: true,
            replace_existing_stems: true,
            source_idx: 0,
            in_progress: false,
            progress: 0.0,
            cancel_token: None,
            demucs_available: None,
            status_msg: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keybindings_defaults_and_conflicts() {
        let mut map = KeyBindingMap::default();
        let conflicts = map.detect_conflicts();
        assert!(
            conflicts.is_empty(),
            "Default keybindings must have no conflicts"
        );

        // Force a conflict
        map.bindings.insert(
            AppAction::PlayPause,
            Shortcut::new("Space", false, false, false),
        );
        map.bindings
            .insert(AppAction::Stop, Shortcut::new("Space", false, false, false));

        let detected = map.detect_conflicts();
        assert_eq!(detected.len(), 1);
        assert_eq!(detected[0].2.key, "Space");
    }

    #[test]
    fn test_keybindings_json_roundtrip() {
        let map = KeyBindingMap::default();
        let json = map.to_json().expect("JSON serialization");
        let restored = KeyBindingMap::from_json(&json).expect("JSON deserialization");

        assert_eq!(restored.bindings.len(), map.bindings.len());
        assert_eq!(
            restored.bindings.get(&AppAction::PlayPause).unwrap().key,
            "Space"
        );
    }

    #[test]
    fn test_split_and_duplicate_keybindings() {
        let map = KeyBindingMap::default();
        let split_shortcut = map
            .bindings
            .get(&AppAction::SplitClip)
            .expect("SplitClip binding");
        assert_eq!(split_shortcut.key, "K");
        assert!(split_shortcut.ctrl);

        let dup_shortcut = map
            .bindings
            .get(&AppAction::DuplicateClip)
            .expect("DuplicateClip binding");
        assert_eq!(dup_shortcut.key, "D");
        assert!(dup_shortcut.ctrl);
    }

    #[test]
    fn test_recent_projects_store_dedup_persist_and_clear() {
        let dir = std::env::temp_dir().join(format!("stem_recent_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store_path = dir.join("recent_projects.json");

        let mut store = RecentProjectsStore::load_from(store_path.clone());
        assert!(store.entries.is_empty());

        let p1 = dir.join("alpha.stem");
        let p2 = dir.join("beta.stem");
        store.record("Alpha", p1.clone(), 1_700_000_000);
        store.record("Beta", p2.clone(), 1_700_000_100);
        store.record("Alpha Renamed", p1.clone(), 1_700_000_200);

        assert_eq!(store.entries.len(), 2);
        assert_eq!(store.entries[0].path, p1);
        assert_eq!(store.entries[0].name, "Alpha Renamed");
        assert_eq!(store.entries[1].path, p2);

        let reloaded = RecentProjectsStore::load_from(store_path.clone());
        assert_eq!(reloaded.entries, store.entries);

        store.toggle_pin(&p2);
        assert!(store.entries[0].pinned);
        assert_eq!(store.entries[0].path, p2);
        assert_eq!(store.entries[1].path, p1);

        store.remove(&p1);
        assert_eq!(store.entries.len(), 1);
        assert_eq!(store.entries[0].path, p2);

        store.clear();
        assert!(store.entries.is_empty());
        let after_clear = RecentProjectsStore::load_from(store_path);
        assert!(after_clear.entries.is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Platform-specific application data directory for `steM.` metadata and recovery files.
pub fn default_app_data_dir() -> std::path::PathBuf {
    #[cfg(target_os = "macos")]
    let base_dir = std::env::var_os("HOME")
        .map(|h| std::path::PathBuf::from(h).join("Library/Application Support"))
        .unwrap_or_else(std::env::temp_dir);

    #[cfg(target_os = "windows")]
    let base_dir = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(std::path::PathBuf::from))
        .unwrap_or_else(std::env::temp_dir);

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let base_dir = std::env::var_os("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share"))
        })
        .unwrap_or_else(std::env::temp_dir);

    base_dir.join("steM")
}

/// A persisted entry in the user's recent projects list.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RecentProjectEntry {
    pub name: String,
    pub path: std::path::PathBuf,
    pub last_modified_unix_secs: u64,
    #[serde(default)]
    pub pinned: bool,
}

/// Persistent recent-projects store backed by atomic JSON writes in the app data directory.
#[derive(Debug, Clone)]
pub struct RecentProjectsStore {
    pub entries: Vec<RecentProjectEntry>,
    pub store_path: std::path::PathBuf,
}

impl RecentProjectsStore {
    pub const MAX_ENTRIES: usize = 12;

    pub fn load_default() -> Self {
        Self::load_from(default_app_data_dir().join("recent_projects.json"))
    }

    pub fn load_from(store_path: std::path::PathBuf) -> Self {
        let entries = std::fs::read_to_string(&store_path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Vec<RecentProjectEntry>>(&raw).ok())
            .unwrap_or_default();
        Self {
            entries,
            store_path,
        }
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.entries) {
            let _ = stem_core::atomic_write_bytes(&self.store_path, json.as_bytes());
        }
    }

    pub fn record(&mut self, name: impl Into<String>, path: std::path::PathBuf, unix_secs: u64) {
        let clean_name = {
            let raw = name.into();
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                path.file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Untitled Project")
                    .to_string()
            } else {
                trimmed.to_string()
            }
        };
        let was_pinned = self
            .entries
            .iter()
            .find(|entry| entry.path == path)
            .is_some_and(|entry| entry.pinned);
        self.entries.retain(|entry| entry.path != path);
        self.entries.insert(
            0,
            RecentProjectEntry {
                name: clean_name,
                path,
                last_modified_unix_secs: unix_secs,
                pinned: was_pinned,
            },
        );
        self.sort_pinned_first();
        self.entries.truncate(Self::MAX_ENTRIES);
        self.save();
    }

    pub fn toggle_pin(&mut self, path: &std::path::Path) {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.path == path) {
            entry.pinned = !entry.pinned;
            self.sort_pinned_first();
            self.save();
        }
    }

    fn sort_pinned_first(&mut self) {
        self.entries.sort_by_key(|entry| !entry.pinned);
    }

    pub fn remove(&mut self, path: &std::path::Path) {
        let prev_len = self.entries.len();
        self.entries.retain(|entry| entry.path != path);
        if self.entries.len() != prev_len {
            self.save();
        }
    }

    pub fn clear(&mut self) {
        if !self.entries.is_empty() {
            self.entries.clear();
            self.save();
        }
    }
}

/// Returns current UNIX epoch timestamp in seconds (or `0` if system clock precedes epoch).
pub fn current_unix_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Returns a file's last modified UNIX timestamp in seconds (falling back to current time).
pub fn file_modified_unix_secs(path: &std::path::Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or_else(current_unix_secs)
}
