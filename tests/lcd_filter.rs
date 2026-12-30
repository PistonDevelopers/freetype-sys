#![cfg(feature = "bundled")]

use freetype_sys::*;

const FTLCDFIL_H: &str = include_str!("../freetype2/include/freetype/ftlcdfil.h");

fn header_value(name: &str) -> FT_LcdFilter {
    FTLCDFIL_H
        .lines()
        .find_map(|line| {
            let (lhs, rhs) = line.split_once('=')?;
            if lhs.trim() != name {
                return None;
            }
            rhs.trim().trim_end_matches(',').trim().parse().ok()
        })
        .unwrap_or_else(|| panic!("{} not found in ftlcdfil.h", name))
}

#[test]
fn lcd_filter_constants_match_bundled_header() {
    assert_eq!(FT_LCD_FILTER_NONE, header_value("FT_LCD_FILTER_NONE"));
    assert_eq!(FT_LCD_FILTER_DEFAULT, header_value("FT_LCD_FILTER_DEFAULT"));
    assert_eq!(FT_LCD_FILTER_LIGHT, header_value("FT_LCD_FILTER_LIGHT"));
    assert_eq!(FT_LCD_FILTER_LEGACY1, header_value("FT_LCD_FILTER_LEGACY1"));
    assert_eq!(FT_LCD_FILTER_LEGACY, header_value("FT_LCD_FILTER_LEGACY"));
}
