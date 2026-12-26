// `FpvFlightDebugEntry.display`: lines of no group.
fn fpv_debug_lines(game: &Game<'_>, d: &mut Displayer) {
    if crate::game::perspective::fpvfreecam_flight::debug_shown(game) {
        for line in mod_fpvfreecam::flight::overlay_lines() {
            d.line(line);
        }
    }
}
