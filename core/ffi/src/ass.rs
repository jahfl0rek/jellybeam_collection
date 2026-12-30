//! Fork only: the styled-subtitle renderer is left out, because its git dependency is not public.
//! The exported surface is unchanged and the constructor fails, so Kotlin runs without an overlay.

use std::sync::Arc;

use crate::CoreError;

/// Never constructed in this build.
#[derive(uniffi::Object)]
pub struct AssOverlay {}

pub(crate) const MAX_SCRIPT_BYTES: usize = 0;

/// Font caps in bytes: one file, and everything one item may load.
#[derive(uniffi::Record, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssFontLimits {
    pub max_font_bytes: u64,
    pub total_bytes: u64,
}

/// One Media3 SSA sample: its media time and payload.
#[derive(uniffi::Record, Debug, Clone, PartialEq, Eq)]
pub struct AssSample {
    pub time_us: i64,
    pub data: Vec<u8>,
}

/// The video's colour matrix (Media3 `ColorInfo.colorSpace`); `Unknown` when not signalled.
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssVideoMatrix {
    Bt601,
    Bt709,
    Bt2020,
    Unknown,
}

#[derive(uniffi::Record, Debug, Clone, PartialEq)]
pub struct AssOverlayStats {
    pub renderer_loaded: bool,
    pub track_selected: bool,
    pub frames_drawn: u64,
    pub last_frame_ms: f32,
    pub window_p90_ms: f32,
    /// The window's p90 per stage: substation layout, canvas blend, window present.
    pub layout_p90_ms: f32,
    pub blend_p90_ms: f32,
    pub present_p90_ms: f32,
    /// `Full`, `Reduced`, `Low` or `Minimal`.
    pub quality: String,
    pub render_width: i32,
    pub render_height: i32,
    pub font_bytes: u64,
    pub fonts_skipped: u32,
    pub events_skipped: u32,
    pub default_font_script: Option<String>,
    pub frames_refused: u32,
    pub input_refusals: u64,
    pub render_memory_bytes: u64,
    pub render_peak_bytes: u64,
    pub max_frame_work: u64,
    pub recent_messages: Vec<String>,
}

#[uniffi::export]
impl AssOverlay {
    #[uniffi::constructor]
    pub fn new() -> Result<Arc<Self>, CoreError> {
        Err(CoreError::Cache {
            detail: "styled subtitle renderer not included in this build".to_string(),
        })
    }

    /// docs/09: the font caps the player's fetch must apply, the same ones the overlay enforces.
    pub fn font_limits(&self) -> AssFontLimits {
        AssFontLimits {
            max_font_bytes: 0,
            total_bytes: 0,
        }
    }

    /// Frees the last item's tracks, renderer and fonts and erases the overlay.
    pub fn begin_item(&self) {}

    /// The current item, captured where it begins and carried by every feed so none lands on the next.
    pub fn item(&self) -> u64 {
        0
    }

    /// A Matroska font attachment for `item`; held, not loaded, until a styled track is shown, and
    /// dropped once `item` has ended.
    pub fn add_font_for(&self, name: String, data: Vec<u8>, item: u64) {
        let _ = name;
        let _ = data;
        let _ = item;
    }

    /// A track's `[Script Info]`/`[V4+ Styles]` header (Media3 `initializationData[1]`) for `item`;
    /// dropped once `item` has ended.
    pub fn add_track_for(&self, key: String, header: Vec<u8>, item: u64) {
        let _ = key;
        let _ = header;
        let _ = item;
    }

    /// docs/13: Media3 SSA samples of `item` in stream order, in one call: a heavy script holds
    /// tens of thousands in its first seconds, and a call each held the first frame. Dropped once
    /// `item` has ended.
    pub fn add_samples_for(&self, key: String, samples: Vec<AssSample>, item: u64) {
        let _ = key;
        let _ = samples;
        let _ = item;
    }

    /// Selects track `key` (or none) of `item`; dropped once `item` has ended.
    pub fn select_for(&self, key: Option<String>, item: u64) {
        let _ = key;
        let _ = item;
    }

    /// Deselects `key` of `item` only if no other track was selected since (docs/18 §3.2); dropped
    /// once `item` has ended.
    pub fn unselect_for(&self, key: String, item: u64) {
        let _ = key;
        let _ = item;
    }

    pub fn set_position(&self, position_us: i64, playing: bool) {
        let _ = position_us;
        let _ = playing;
    }

    pub fn set_video_size(&self, width: i32, height: i32) {
        let _ = width;
        let _ = height;
    }

    /// docs/13: the video's colour space, for the selected track's `YCbCr Matrix` conversion.
    pub fn set_video_colour(
        &self,
        matrix: AssVideoMatrix,
        full_range: bool,
        hdr: bool,
        height: i32,
    ) {
        let _ = matrix;
        let _ = full_range;
        let _ = hdr;
        let _ = height;
    }

    /// docs/12 §16: percent the bottom dialogue rises while the OSD is up.
    pub fn set_line_lift(&self, percent: f64) {
        let _ = percent;
    }

    /// docs/09: true while a styled track's fonts are still arriving, so it never draws in stand-ins.
    pub fn hold_frames(&self, held: bool) {
        let _ = held;
    }

    /// Adopts a window handle from `AssSurfaces.nativeAcquire`; the overlay releases it.
    pub fn attach_surface(&self, handle: i64, width: i32, height: i32) {
        let _ = handle;
        let _ = width;
        let _ = height;
    }

    /// Returns once the window is released, so the surface may then be destroyed; waits at most for
    /// one copy into the window, never for a frame.
    pub fn detach_surface(&self) {}

    pub fn stats(&self) -> AssOverlayStats {
        AssOverlayStats {
            quality: String::new(),
            renderer_loaded: false,
            track_selected: false,
            frames_drawn: 0,
            last_frame_ms: 0.0,
            window_p90_ms: 0.0,
            layout_p90_ms: 0.0,
            blend_p90_ms: 0.0,
            present_p90_ms: 0.0,
            render_width: 0,
            render_height: 0,
            font_bytes: 0,
            fonts_skipped: 0,
            events_skipped: 0,
            default_font_script: None,
            frames_refused: 0,
            input_refusals: 0,
            render_memory_bytes: 0,
            render_peak_bytes: 0,
            max_frame_work: 0,
            recent_messages: Vec::new(),
        }
    }
}

impl AssOverlay {
    /// docs/18 §3.2: a whole sidecar script for `item`; blocks until the render thread has parsed it.
    pub(crate) fn add_script(&self, key: String, data: Vec<u8>, item: u64) -> bool {
        let _ = key;
        let _ = data;
        let _ = item;
        false
    }
}

/// `tv.jellybeam.player.ass.AssSurfaces.nativeAcquire(Surface): Long` -- 0, there is no renderer.
#[cfg(target_os = "android")]
#[no_mangle]
pub unsafe extern "system" fn Java_tv_jellybeam_player_ass_AssSurfaces_nativeAcquire(
    _env: *mut std::ffi::c_void,
    _this: *mut std::ffi::c_void,
    _surface: *mut std::ffi::c_void,
) -> i64 {
    0
}
