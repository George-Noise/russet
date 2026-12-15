//! The letterbox fit math: the scale is the smaller axis ratio, both
//! fitted dims integral and inside the box.

use super::super::thumbnail::fit_size;
use super::super::*;

#[test]
fn a_wide_picture_letterboxes_to_the_full_box_width() {
    assert_eq!(fit_size(1600, 900, THUMB_WIDTH, THUMB_HEIGHT), (64.0, 36.0));
}

#[test]
fn a_tall_picture_letterboxes_to_the_full_box_height() {
    assert_eq!(fit_size(900, 1600, THUMB_WIDTH, THUMB_HEIGHT), (27.0, 48.0));
}

#[test]
fn a_four_by_three_picture_fills_the_box_exactly() {
    assert_eq!(fit_size(640, 480, THUMB_WIDTH, THUMB_HEIGHT), (64.0, 48.0));
}

#[test]
fn a_square_picture_fills_the_height_and_letterboxes_the_width() {
    assert_eq!(fit_size(100, 100, THUMB_WIDTH, THUMB_HEIGHT), (48.0, 48.0));
}
