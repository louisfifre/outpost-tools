use std::sync::OnceLock;

use mere_ui::tokens;
use mere_ui::{GUTTER, ROW_GAP, SHARE_MIN, SWATCH_W, TextLook, Tone, WIDTH_MIN};

use crate::bands::{HEIGHT_STEPS, SEA, SEA_DEPTHS, band_names};
use crate::overflow::NARROW_BAR;
use crate::settings::{SETTINGS, widest_number_text};
use crate::text;

pub const PANEL_MIN: f32 = 220.0;
pub const PANEL_MAX: f32 = 330.0;
pub const MAP_MIN: f32 = 238.0;
pub const GAP: f32 = 28.0;
pub const GAP_STACKED: f32 = 16.0;
pub const MIN_HEIGHT: f32 = 600.0;

pub const FIG_GAP: f32 = 14.0;
pub const FIG_VALUE: f32 = WIDTH_MIN;
pub const FIG_CHANGE: f32 = SHARE_MIN;
const LIST_CHROME: f32 = SWATCH_W + 3.0 * ROW_GAP + SHARE_MIN;
const LIST_WIDTH: &str = "10,000 blocks";
const FIG_CELLS: f32 = FIG_VALUE + FIG_CHANGE;

const fn max(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

const fn ceil(x: f32) -> f32 {
    let t = x as i32 as f32;
    if t < x { t + 1.0 } else { t }
}

pub const fn gaps(open: usize) -> usize {
    open + 2
}

pub const fn beside_min(open: usize) -> f32 {
    gaps(open) as f32 * GAP + open as f32 * PANEL_MIN + MAP_MIN
}

pub const STACK_AT: f32 = beside_min(2);
pub const STACKED_MIN: f32 = 2.0 * PANEL_MIN + 3.0 * GAP_STACKED;
pub const MIN_WIDTH: f32 = ceil(max(NARROW_BAR, STACKED_MIN));

fn body() -> TextLook {
    TextLook::body(Tone::Text)
}

pub fn setting_field() -> f32 {
    static FIELD: OnceLock<f32> = OnceLock::new();
    *FIELD.get_or_init(|| body().width(&widest_number_text()) + 2.0 * (tokens::FRAME + tokens::INSET))
}

fn natural_of(rows: impl Iterator<Item = f32>) -> f32 {
    let widest = rows.map(|w| w + GUTTER).filter(|w| *w <= PANEL_MAX).fold(PANEL_MIN, f32::max);
    (widest - 1e-3).ceil()
}

pub fn natural() -> [f32; 2] {
    static NATURAL: OnceLock<[f32; 2]> = OnceLock::new();
    *NATURAL.get_or_init(|| {
        let b = body();
        let settings = SETTINGS.iter().map(|s| b.width(s.label) + 2.0 * mere_ui::tokens::GAP + setting_field());
        let figures = text::FIGURE_NAMES.iter().map(|n| b.width(n) + 2.0 * FIG_GAP + FIG_CELLS);
        let bands = band_names(SEA, &HEIGHT_STEPS, &SEA_DEPTHS).into_iter().map(|n| b.width(&n) + b.width(LIST_WIDTH) + LIST_CHROME);
        [natural_of(settings), natural_of(figures.chain(bands))]
    })
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Plan {
    pub stacked: bool,
    pub widths: [f32; 2],
}

fn count(open: [bool; 2]) -> usize {
    open.iter().filter(|o| **o).count()
}

pub fn is_stacked(width: f32, open: [bool; 2]) -> bool {
    let n = count(open);
    n > 0 && width < beside_min(n)
}

pub fn plan(width: f32, open: [bool; 2], dragged: [Option<f32>; 2]) -> Plan {
    let n = count(open);
    if is_stacked(width, open) {
        let w = if n == 2 { ((width - 3.0 * GAP_STACKED) / 2.0 + 1e-3).floor() } else { width - 2.0 * GAP_STACKED };
        return Plan { stacked: true, widths: [if open[0] { w } else { 0.0 }, if open[1] { w } else { 0.0 }] };
    }
    let nat = natural();
    let mut w = [0, 1].map(|i| if open[i] { dragged[i].unwrap_or(nat[i]) } else { 0.0 });
    let room = width - gaps(n) as f32 * GAP - MAP_MIN;
    let over = w[0] + w[1] - room;
    let mut held = false;
    if over > 0.0 {
        let slack = [0, 1].map(|i| if open[i] { (w[i] - PANEL_MIN).max(0.0) } else { 0.0 });
        let total = slack[0] + slack[1];
        if total > 0.0 {
            let k = (over / total).min(1.0);
            for i in 0..2 {
                w[i] -= slack[i] * k;
            }
            held = k < 1.0;
        }
    }
    let mut out = w.map(|v| (v + 1e-3).floor());
    if held {
        let mut spare = (room - out[0] - out[1] + 1e-3).floor();
        let mut order = [0, 1];
        order.sort_by(|&a, &b| (w[b] - out[b]).total_cmp(&(w[a] - out[a])));
        for i in order {
            if spare >= 1.0 && open[i] {
                out[i] += 1.0;
                spare -= 1.0;
            }
        }
    }
    Plan { stacked: false, widths: out }
}

pub fn clamp_drag(width: f32, open: [bool; 2], other: f32, wanted: f32) -> f32 {
    let most = width - gaps(count(open)) as f32 * GAP - MAP_MIN - other;
    (wanted.clamp(PANEL_MIN, most.max(PANEL_MIN)) + 1e-3).floor()
}
