//! Stereo LED matrix that bursts outward from a center divider.
//! Color goes green (inner) -> yellow -> red (outer), with peak hold.
//!
//! The frame is returned as UTF-8 text with SGR escapes instead of the
//! 0xff cell buffer: the cell buffer always sets an explicit background
//! color, the text path keeps the terminal's default background.

use cliamp_plugin::{Frame, Reply, Value, plugin};
use std::cell::Cell;

const RESET: &str = "\x1b[0m";
// ANSI 16-color SGR codes (30-37 / 90-97) so the terminal theme
// (Omarchy, etc.) drives the actual RGB values. 256-color slots would
// be hardcoded and ignore the theme.
const DIM: &str = "\x1b[90m"; // bright black: grey in most themes
const DIVIDER: &str = "\x1b[91m│\x1b[0m";

const LED_ON: &str = "■";
const LED_OFF: &str = "·";
const PEAK: &str = "■";
const GAP: &str = " "; // spacer between LEDs for matrix dot look

// Cap on the matrix height, one row per band. A taller panel centers
// the matrix vertically.
const MAX_ROWS: usize = 10;

// Frames the peak hangs before it decays.
const PEAK_HOLD: u64 = 6;
// Peak loss per frame after the hold expires.
const PEAK_DECAY: f64 = 0.035;

/// Peak level (0..1) per row and the frame it was last refreshed.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Peaks {
    level: [f64; MAX_ROWS],
    frame: [u64; MAX_ROWS],
}

thread_local! {
    static PEAKS: Cell<Peaks> = const { Cell::new(Peaks { level: [0.0; MAX_ROWS], frame: [0; MAX_ROWS] }) };
}

/// Distance to center, normalized 0..1 -> LED tier.
/// Orange has no ANSI-16 slot; the gradient drops it and rebalances the
/// thresholds across green (bright + normal), yellow, red.
fn tier_color(d: f64) -> &'static str {
    if d < 0.30 {
        "\x1b[92m" // bright green
    } else if d < 0.60 {
        "\x1b[32m" // green
    } else if d < 0.85 {
        "\x1b[93m" // bright yellow (warmest before red)
    } else {
        "\x1b[91m" // bright red
    }
}

/// Maps a row (1..n_rows) to a band so all 10 bands are represented even
/// if the panel is short. Missing bands count as 0.
fn band_for_row(bands: &[f32], row: usize, n_rows: usize) -> f64 {
    let idx = ((row - 1) * 10 / n_rows + 1).clamp(1, 10);
    bands.get(idx - 1).copied().unwrap_or(0.0) as f64
}

/// One LED slot: tier-colored ON, PEAK marker, or dim OFF dot.
fn cell(i: usize, lit: usize, peak_cell: usize, d: f64) -> String {
    if i <= lit {
        format!("{}{LED_ON}", tier_color(d))
    } else if i == peak_cell && peak_cell > 0 {
        format!("{}{PEAK}", tier_color(d))
    } else {
        format!("{DIM}{LED_OFF}")
    }
}

/// Peak hold: snaps up to the level, decays slowly after a short hold.
fn update_peak(peaks: &mut Peaks, row: usize, level: f64, frame: u64) -> f64 {
    let r = row - 1;
    let mut pk = peaks.level[r];
    if level >= pk {
        pk = level;
        peaks.frame[r] = frame;
    } else if frame.saturating_sub(peaks.frame[r]) > PEAK_HOLD {
        pk = level.max(pk - PEAK_DECAY);
    }
    peaks.level[r] = pk;
    pk
}

/// Draws one frame and returns the new peaks. Returns an empty string
/// and leaves the peaks unchanged if the panel is too small.
fn render(bands: &[f32], frame: u64, rows: usize, cols: usize, mut peaks: Peaks) -> (String, Peaks) {
    if cols < 9 || rows < 1 {
        return (String::new(), peaks);
    }
    let n_rows = rows.min(MAX_ROWS);
    // Layout: n_leds * 2 - 1 chars per half (LED + GAP, no trailing gap),
    // plus " | " around the divider. So 2 * (2*n_leds - 1) + 3 <= cols.
    let n_leds = ((cols - 3) / 4).max(2);
    let dist = |i: usize| (i - 1) as f64 / (n_leds - 1).max(1) as f64;

    // Center the capped matrix vertically inside the panel.
    let mut lines = vec![String::new(); (rows - n_rows) / 2];
    for row in 1..=n_rows {
        let level = band_for_row(bands, row, n_rows);
        let pk = update_peak(&mut peaks, row, level, frame);

        let lit = (level * n_leds as f64 + 0.5).floor() as usize;
        let peak_cell = (pk * n_leds as f64 + 0.5).floor() as usize;

        // Left half: outer -> inner so the bar grows from center outward.
        let left: Vec<String> = (1..=n_leds).rev().map(|i| cell(i, lit, peak_cell, dist(i))).collect();
        // Right half: inner -> outer.
        let right: Vec<String> = (1..=n_leds).map(|i| cell(i, lit, peak_cell, dist(i))).collect();

        lines.push(format!(
            "{}{RESET}{GAP}{DIVIDER}{GAP}{}{RESET}",
            left.join(GAP),
            right.join(GAP)
        ));
    }
    (lines.join("\n"), peaks)
}

fn handle(method: &str, _: &Value) -> Reply {
    if method == "vis.init" {
        PEAKS.set(Peaks::default());
    }
    Ok(Value::Null)
}

fn draw(f: &Frame) -> Vec<u8> {
    let (text, peaks) = render(&f.bands, f.number, f.rows, f.cols, PEAKS.get());
    PEAKS.set(peaks);
    text.into_bytes()
}

plugin!(handle, draw);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_too_small_draws_nothing() {
        let peaks = Peaks { level: [0.3; MAX_ROWS], frame: [4; MAX_ROWS] };
        assert_eq!(render(&[1.0; 10], 1, 5, 8, peaks), (String::new(), peaks));
        assert_eq!(render(&[1.0; 10], 1, 0, 80, peaks).0, "");
        assert_ne!(render(&[1.0; 10], 1, 5, 9, peaks).0, "");
    }

    #[test]
    fn capped_matrix_is_centered_vertically() {
        let (text, _) = render(&[0.5; 10], 1, 44, 80, Peaks::default());
        let lines: Vec<&str> = text.split('\n').collect();
        let top = (44 - MAX_ROWS) / 2;
        assert_eq!(lines.len(), top + MAX_ROWS);
        assert!(lines[..top].iter().all(|s| s.is_empty()));
        assert!(!lines[top].is_empty());
    }

    #[test]
    fn small_panel_has_no_top_padding() {
        let (text, _) = render(&[0.5; 10], 1, 5, 80, Peaks::default());
        assert_eq!(text.split('\n').count(), 5);
        assert!(text.split('\n').all(|s| !s.is_empty()));
    }

    #[test]
    fn short_panel_spreads_all_bands_over_its_rows() {
        let bands: Vec<f32> = (1..=10).map(|b| b as f32).collect();
        let picked = |n_rows| (1..=n_rows).map(|r| band_for_row(&bands, r, n_rows)).collect::<Vec<_>>();
        assert_eq!(picked(5), [1.0, 3.0, 5.0, 7.0, 9.0]);
        assert_eq!(picked(10), (1..=10).map(f64::from).collect::<Vec<_>>());
        assert_eq!(band_for_row(&[], 1, 5), 0.0);
    }

    #[test]
    fn peak_snaps_up_holds_and_decays() {
        let mut p = Peaks::default();
        assert_eq!(update_peak(&mut p, 1, 0.8, 10), 0.8);
        assert_eq!(update_peak(&mut p, 1, 0.0, 16), 0.8);
        let pk = update_peak(&mut p, 1, 0.0, 17);
        assert!((pk - (0.8 - PEAK_DECAY)).abs() < 1e-12);
        assert_eq!(update_peak(&mut p, 1, 0.9, 18), 0.9);
        assert_eq!(p.frame[0], 18);
    }
}
