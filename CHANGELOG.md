# Changelog

All notable changes to **steM.** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [2027.1.0] - 2027-01-01

### Changed
- First release of 2027.
- Migrated workspace dependencies to `thiserror` `2.0.24` and `rtrb` `0.4.1` (kept `flacenc` on `0.4.0` because `0.5.1` failed the Symphonia FLAC roundtrip test).
- Updated `softprops/action-gh-release` workflow action to `3.1.1`.
- Synced `fuzz/Cargo.lock` with `2027.1.0` workspace crates.

## [2026.12.4] - 2026-12-28

### Added
- **Live Parametric EQ Spectrum Overlay**: Translucent FFT spectrum analyzer overlay and boost/cut curve fill in the EQ dialog (`effects.rs`).
- **Time-Stretch & Pitch-Shift DSP**: Pure-Rust WSOLA `time_stretch_wsola` and `pitch_shift_semitones` in `stem-dsp`.
- **Strip Silence**: Automatic silence detection (`detect_silence_ranges`) and undoable `Edit → Time Selection → Strip Silence` action.
- **Collect All and Save**: Wired `Project::collect_all_and_save` into `File → Collect All and Save...`.
- **Welcome Screen Search & Pin**: Filter recent projects by name/path and pin favorite projects to the top (`recent_projects.json`).

## [2026.12.3] - 2026-12-25

### Changed
- Migrated UI stack to `egui` / `eframe` `0.38.1`.
- Migrated audio I/O and resampling to `cpal` `0.18.2`, `rubato` `5.1.1`, and `ron` `0.12.3`.
- Updated GitHub Actions workflows and compatible `Cargo.lock` dependencies.

## [2026.12.2] - 2026-12-16

### Fixed
- Fixed Welcome Screen template card vertical layout, two-column alignment, and Preferences button localization key.

## [2026.12.1] - 2026-12-16

### Added
- Added professional Welcome Screen / Audio Production Hub (`AppViewMode::Welcome`) with `Empty`, `Podcast (2 Hosts)`, `Voiceover`, and `Music Production` templates, persistent recent projects, and Studio Information panel.

## [2026.12.0] - 2026-12-16

### Changed
- Migrated decoder to `symphonia` `0.6.1`, `rfd` `0.18.0`, and `fluent-bundle` `0.16.0`.

### Fixed
- Resolved `fuzz_decode` FLAC `VORBIS_COMMENT` OOM crash and hardened real-time audio callback against `NaN`/`±Inf` propagation and out-of-range bus indices.

## [0.5.0] - 2026-11-14

### Added
- **Workflow & Ergonomics**:
  - **Drag & Drop Audio Import**: Drop `.wav`, `.mp3`, `.flac`, `.ogg`, `.aac`, `.m4a` files directly onto timeline tracks at the cursor position.
  - **Time Selection Actions**: Direct Ripple Delete, Split at Selection, Silence Selection, and Export Selected Range from the timeline context and export dialog.
  - **Snap to Grid & Auto-Crossfade**: Transport `Snap` toggle with Second / Beat / Bar grid modes, plus automatic equal-power crossfades when overlapping clips on the same track.
- **Podcast & Creator Audio Tools**:
  - **Noise Gate & De-Esser DSP Modules**: Real-time zero-allocation Noise Gate (threshold, attack, hold, release, range) and sidechain band-pass De-Esser in `stem-dsp`.
  - **Effect Rack Presets**: One-click chains for *Podcast Vocal*, *Warm Radio*, and *Clean Speech*.
  - **MP3 & OGG Vorbis Export**: Lossy export support via `mp3lame-encoder` (128 / 192 / 320 kbps CBR) and `vorbis_rs` (quality presets).
  - **Platform Loudness Targets**: EBU R128 normalization presets for Spotify/YouTube (`-14.0 LUFS`), Podcasts (`-16.0 LUFS`), and Broadcast (`-23.0 LUFS`).
- **Recording & Mixer Experience**:
  - **Audible Metronome (Click Track)**: Zero-allocation oscillator click synthesis in the audio callback with transport toggle, BPM sync, and count-in/recording support.
  - **Per-Track Live VU Meters**: Lock-free `track_peaks` telemetry rendered live on timeline track headers and mixer channel strips.
  - **Clip Gain Line**: Drag the horizontal clip gain handle directly on clip bodies (`-24 dB` to `+12 dB`) with live dB feedback.
- **Project & Batch Export**:
  - **Project Templates**: *Empty Project*, *2-Person Podcast*, *Vocal + Backing Track*, and *Audio Cleanup Studio* under *File -> New from Template*.
  - **Chapter Marker Batch Export**: Export marker-delimited segments into numbered audio files automatically.
- **Complete EN/TR Localization**:
  - Added full English and Turkish translations across timeline, effects rack, waveform editor, and dialogs with strict key-parity tests.

### Fixed
- **Add Track Index-Out-Of-Bounds Panic**: Fixed panic in `render_timeline_view` when adding or deleting tracks dynamically during UI rendering by recomputing `track_heights` and `track_y_offsets` before drawing waveform lanes.
- **Metronome Playback on Empty Timeline**: Fixed `process_interleaved` so metronome clicks synthesize even when no audio clips are loaded or past the end of existing clips, and synced BPM changes immediately while playing.

---

## [0.1.5] - 2026-11-07

### Added
- **Modern Studio DAW UI Overhaul**:
  - Refined studio dark carbon theme (`#121419`), panel fill (`#16181e`), and neon blue/cyan accents (`#38bdf8`).
  - Studio hairline borders (`1.0px #262a34`, active `#38bdf8`) with expanded button padding and comfortable margins.
  - Studio pill transport controls: vibrant emerald active Play button, silver Stop, studio crimson Record, and cyan Loop pill.
  - Recessed LCD digital timecode display (`#0c0e12`) with glowing monospace digits (`#34d399`), mode tag, and one-click cycling between Timecode, SMPTE, Bars/Beats, and Samples.
  - Connected segmented view switcher pill for Multitrack and Waveform editor modes.
  - Dedicated DAW-standard studio square track buttons: Mute (`M`), Solo (`S`), and Arm (`R`) with distinct color codes.
  - Audio clip cards with dedicated 16px titlebar strips, preventing waveforms from clashing with clip titles.
  - Subtle zero-crossing center line across waveform bodies, rendered with multi-resolution `PeakPyramid` in studio cyan.
  - Embedded high-resolution vector application branding logo next to the top menu bar title.
- **Audacity-Style Rectangular Time Selection**:
  - Dragging empty canvas space (or holding Shift over clips) draws a semi-transparent blue selection box across all tracks and ruler.
  - Left and right edge handles allow resizing the selection range dynamically.
  - Single-click repositions the playhead cursor at the clicked timestamp and clears the selection.
  - `Escape` key clears the active time range selection.
  - Playback automatically respects selection boundaries, stopping or looping at the end of the range.
- **Timeline Panning & Navigation**:
  - Horizontal timeline scrolling via `Shift + Mouse Wheel`.
  - Vertical track lane scrolling via standard `Mouse Wheel`.
  - Simultaneous horizontal and vertical panning via `Middle-Click Drag`.
  - Interactive horizontal and vertical scrollbars.
- **Editing Keyboard Shortcuts**:
  - Split clip under playhead with `Ctrl+K`.
  - Duplicate selected clip with `Ctrl+D`.
- **Unsaved Changes Dialog**:
  - Added save confirmation modal on close request (`close_requested()` and `File -> Exit`) with "Kaydet", "Kaydetmeden Kapat", and "İptal".

### Changed
- **Audio Import & Decoding Optimization**:
  - Completely refactored `decode_stream` in `stem-audio` to wrap the decoding pipeline once instead of calling `catch_unwind_silent` per packet.
  - Eliminated up to 200,000 closure allocations and lock contentions per audio file import, speeding up loading by up to 10x.
  - Pre-reserved vector capacities based on container header estimates.
- **Top Menu Bar Clean-Up**:
  - Removed top-level language switcher dropdown; language selection is now cleanly organized inside the Preferences dialog.
- **Case-Insensitive Audio Import**:
  - Expanded file dialog filters on Linux/Unix to support uppercase audio extensions (`.MP3`, `.WAV`, `.FLAC`, `.OGG`, `.AAC`, `.M4A`, `.AIFF`).

### Fixed
- **Clip Dragging Crash Fixed**:
  - Fixed `f32.clamp` panic (`min > max, or either was NaN`) caused by dragging or trimming clip ends past boundary thresholds.
  - Enforced minimum clip duration and guarded fade handle hitboxes.
- **Unsaved Close Infinite Loop Fixed**:
  - Resolved dialog re-triggering loop upon choosing "Don't Save" by adding a `force_close` bypass flag.
- **Missing Font Glyphs Fixed**:
  - Replaced unsupported emoji codepoints (`🎚` and `📊`) with clean, universal text labels ("Mikser" and "Spektrogram").

---

## [0.1.1] - 2026-10-31

### Added
- Multi-resolution PeakPyramid waveform caching.
- Lock-free ring buffer communication with real-time audio threads.
- Comprehensive security and robustness test suites.

---

## [0.1.0] - 2026-10-30

### Added
- Initial public release of steM. multi-track audio workstation.
- Non-destructive RON project format and audio engine.
