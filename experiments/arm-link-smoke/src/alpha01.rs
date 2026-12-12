//! Single frame, then return to the native stop or fault branch.
use super::{candidate_lcd, candidate_mmio, candidate_watchdog};
use zlink_core::{communication_ui::{alpha01_row, HEIGHT, WIDTH},
                 panel_init::PanelControl, panel_transfer::send_tile};

fn inhibit() -> bool { candidate_mmio::candidate_rf_off_mmio() == 0 }

#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_native_diagnostic() -> u32 {
    if !inhibit() { return 1; }
    let flags = candidate_watchdog::candidate_watchdog_observe();
    let Ok(mut panel) = candidate_lcd::open(240_000_000, 0xc0, true) else { return 2; };
    let mut row = [0u16; WIDTH];
    let drawn = (0..HEIGHT).all(|y| {
        alpha01_row(&mut row, y, flags).is_ok() && send_tile(&mut panel, y, 1, &row).is_ok()
    });
    if !drawn || !inhibit() || panel.backlight(true).is_err() || !inhibit() {
        let _ = panel.backlight(false);
        return 3;
    }
    0
}
