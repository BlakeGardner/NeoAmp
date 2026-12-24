//! Text rendering: the skin's 5x6 bitmap font (text.bmp) and TrueType fonts for the playlist
//! and the menus. The TrueType fonts are built into NeoAmp, which reads none from the system,
//! so the text looks the same everywhere: the font a skin's `pledit.txt` names gets the
//! built-in one made to stand in for it.

use ab_glyph::{Font as _, FontRef, PxScale, ScaleFont as _, point};

use crate::canvas::{Canvas, Image, Rect};
use crate::shortcut::Style;
use crate::skin::Skin;
use crate::sprites::font as f;

/// Map a character to its (column, row) in text.bmp. Unknown characters map to a space.
pub fn glyph_pos(ch: char) -> (i32, i32) {
    let ch = ch.to_ascii_uppercase();
    match ch {
        'A'..='Z' => ((ch as u8 - b'A') as i32, 0),
        '"' => (26, 0),
        '@' => (27, 0),
        '0'..='9' => ((ch as u8 - b'0') as i32, 1),
        '…' => (10, 1),
        '.' => (11, 1),
        ':' => (12, 1),
        '(' => (13, 1),
        ')' => (14, 1),
        '-' => (15, 1),
        '\'' | '`' => (16, 1),
        '!' => (17, 1),
        '_' => (18, 1),
        '+' => (19, 1),
        '\\' => (20, 1),
        '/' => (21, 1),
        '[' => (22, 1),
        ']' => (23, 1),
        '^' => (24, 1),
        '&' => (25, 1),
        '%' => (26, 1),
        ',' => (27, 1),
        '=' => (28, 1),
        '$' => (29, 1),
        '#' => (30, 1),
        'Å' | 'å' => (0, 2),
        'Ö' | 'ö' => (1, 2),
        'Ä' | 'ä' => (2, 2),
        '?' => (3, 2),
        '*' => (4, 2),
        _ => (30, 0),
    }
}

/// Draw a sequence of characters with the skin bitmap font at (x, y), clipped to `clip`.
pub fn draw_bitmap_chars<I>(c: &mut Canvas, skin: &Skin, chars: I, x: i32, y: i32, clip: Rect)
where
    I: IntoIterator<Item = char>,
{
    let mut px = x;
    for ch in chars {
        if px >= clip.right() {
            break;
        }
        let (col, row) = glyph_pos(ch);
        skin.blit_clipped(c, f::glyph(col, row), px, y, clip);
        px += f::GLYPH_W;
    }
}

/// Draw `text` with the skin bitmap font at (x, y), clipped to `clip`.
pub fn draw_bitmap_text(c: &mut Canvas, skin: &Skin, text: &str, x: i32, y: i32, clip: Rect) {
    draw_bitmap_chars(c, skin, text.chars(), x, y, clip);
}

#[must_use]
pub fn bitmap_text_width(text: &str) -> i32 {
    i32::try_from(text.chars().count())
        .unwrap_or(i32::MAX / 2)
        .saturating_mul(f::GLYPH_W)
}

/// A small TrueType font, rendered antialiased. The playlist's has half-pixel letter spacing
/// (the same metrics Webamp uses for its pixel-matched reproduction); the menus' has none.
#[derive(Clone)]
pub struct TtfFont {
    font: fontdue::Font,
    /// Draws the characters `font` has no glyph for (the menus' key symbols on macOS).
    fallback: Option<fontdue::Font>,
    /// Draws the Chinese, Japanese and Korean characters the other built-in fonts lack. It is
    /// outlined as it is drawn, not parsed up front like `font`, since it has some 49,000
    /// glyphs; the reference is into the static bytes built into the program.
    cjk: FontRef<'static>,
    px: f32,
    ascent: i32,
    descent: i32,
    letter_spacing: f32,
}

// The fonts built into NeoAmp. NeoAmp reads no fonts from the system, so the text looks the
// same on every system: fontdue draws the Latin fonts and ab_glyph draws the CJK fallback,
// which parses a glyph only when first drawn. `fonts/README.md` says where each comes from
// and under which licence.

/// Liberation Sans, made to Arial's measurements: the playlist's font for Arial (nearly every
/// skin names it) and for any family not built in, and the menus' and dialogs' font.
const SANS: &[u8] = include_bytes!("../fonts/LiberationSans-Regular.ttf");
/// Liberation Mono, made to Courier New's measurements.
const MONO: &[u8] = include_bytes!("../fonts/LiberationMono-Regular.ttf");
/// Liberation Serif, made to Times New Roman's measurements.
const SERIF: &[u8] = include_bytes!("../fonts/LiberationSerif-Regular.ttf");
/// Wine's Tahoma, its free stand-in for Microsoft's.
const TAHOMA: &[u8] = include_bytes!("../fonts/tahoma.ttf");
/// DejaVu Sans, which has the key symbols macOS writes shortcuts with (⌘ ⌥ ⇧ ← → ⌦), which
/// the menus' font lacks.
const DEJAVU_SANS: &[u8] = include_bytes!("../fonts/DejaVuSans.ttf");
/// Droid Sans Fallback, with the Chinese, Japanese and Korean characters the other built-in
/// fonts lack. It has no Latin letters, digits or punctuation, so it is used only where the
/// font the skin asks for has no glyph.
const DROID_SANS_FALLBACK: &[u8] = include_bytes!("../fonts/DroidSansFallback.ttf");

/// The font families skins name, matched ignoring case as Windows matched them, and the
/// built-in font each gets: one made to the same measurements where there is one, else the
/// nearest in look and width.
const BUILT_IN: &[(&str, &[u8])] = &[
    ("Arial", SANS),
    ("Helvetica", SANS),
    ("Liberation Sans", SANS),
    ("Courier New", MONO),
    ("Courier", MONO),
    ("Andale Mono", MONO),
    // Within a pixel in 50 characters of Lucida Console's width.
    ("Lucida Console", MONO),
    ("Lucida Sans Typewriter", MONO),
    // Old X11 skins (from XMMS) name X's own fonts.
    ("Fixed", MONO),
    ("Liberation Mono", MONO),
    ("Times New Roman", SERIF),
    ("Times", SERIF),
    ("Liberation Serif", SERIF),
    ("Tahoma", TAHOMA),
    // Windows' bitmap font, which Tahoma was drawn after.
    ("MS Sans Serif", TAHOMA),
    ("Microsoft Sans Serif", TAHOMA),
    // About 3% narrower than Verdana, and like it in look.
    ("Verdana", DEJAVU_SANS),
    ("Lucida Sans", DEJAVU_SANS),
    ("Lucida Sans Unicode", DEJAVU_SANS),
    ("DejaVu Sans", DEJAVU_SANS),
];

impl std::fmt::Debug for TtfFont {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TtfFont")
            .field("px", &self.px)
            .field("ascent", &self.ascent)
            .field("descent", &self.descent)
            .field("letter_spacing", &self.letter_spacing)
            .field("fallback", &self.fallback.is_some())
            .finish_non_exhaustive()
    }
}

impl TtfFont {
    /// The playlist font as Winamp rendered it: a 9px Arial-like face.
    pub const DEFAULT_PX: f32 = 9.0;
    /// The playlist's letter spacing.
    const PLAYLIST_SPACING: f32 = 0.5;

    /// The playlist's default font: the built-in Liberation Sans, made to Arial's measurements.
    #[must_use]
    pub fn load_default(px: f32) -> TtfFont {
        Self::built_in(SANS, px, Self::PLAYLIST_SPACING)
    }

    /// The playlist font a skin names (`Font=` in its `pledit.txt`): the built-in font for that
    /// family (`BUILT_IN`), else the default (see [`TtfFont::load_default`]).
    #[must_use]
    pub fn load_playlist(family: &str, px: f32) -> TtfFont {
        let family = family.trim();
        let bytes = BUILT_IN
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(family))
            .map(|&(_, bytes)| bytes);
        if bytes.is_none() && !family.is_empty() {
            log::info!("the skin's font {family} is not built in; the playlist uses the default");
        }
        Self::built_in(bytes.unwrap_or(SANS), px, Self::PLAYLIST_SPACING)
    }

    /// The menus' and dialogs' font: the built-in Liberation Sans, without letter spacing, with
    /// a fallback for the symbols this platform's shortcuts are written with.
    #[must_use]
    pub fn load_menu(px: f32) -> TtfFont {
        Self::built_in(SANS, px, 0.0).with_symbols(Style::CURRENT.symbols())
    }

    /// One of the fonts built into NeoAmp, with its sizes worked out for `px`.
    fn built_in(bytes: &[u8], px: f32, letter_spacing: f32) -> TtfFont {
        let cjk = FontRef::try_from_slice(DROID_SANS_FALLBACK)
            .expect("the built-in CJK font is a TrueType file that ab_glyph reads");
        Self::sized(Self::parse(bytes, px), px, letter_spacing, cjk)
    }

    /// This font, drawing those of `symbols` it lacks with the built-in DejaVu Sans, which has
    /// all the symbols shortcuts are written with.
    #[must_use]
    pub fn with_symbols(self, symbols: &[char]) -> TtfFont {
        if symbols.iter().all(|&ch| self.font.has_glyph(ch)) {
            return self;
        }
        let fallback = Some(Self::parse(DEJAVU_SANS, self.px));
        TtfFont { fallback, ..self }
    }

    /// A built-in font file, made ready for `px`.
    fn parse(bytes: &[u8], px: f32) -> fontdue::Font {
        let settings = fontdue::FontSettings {
            scale: px,
            ..Default::default()
        };
        fontdue::Font::from_bytes(bytes, settings)
            .expect("the built-in fonts are TrueType files that fontdue reads")
    }

    fn sized(font: fontdue::Font, px: f32, letter_spacing: f32, cjk: FontRef<'static>) -> TtfFont {
        let metrics = font.horizontal_line_metrics(px);
        let ascent = metrics.map_or(px.round() as i32, |m| m.ascent.round() as i32);
        // fontdue reports the descent as a negative number.
        let descent = metrics.map_or(0, |m| (-m.descent).round() as i32);
        TtfFont {
            font,
            fallback: None,
            cjk,
            px,
            ascent,
            descent,
            letter_spacing,
        }
    }

    /// The same face at another size.
    #[must_use]
    pub fn resized(&self, px: f32) -> TtfFont {
        TtfFont {
            fallback: self.fallback.clone(),
            ..Self::sized(self.font.clone(), px, self.letter_spacing, self.cjk.clone())
        }
    }

    /// Whether `ch` is drawn from the CJK fallback font: the font has no glyph for it and
    /// neither has the symbol fallback.
    fn uses_cjk(&self, ch: char) -> bool {
        !self.font.has_glyph(ch)
            && !self
                .fallback
                .as_ref()
                .is_some_and(|fallback| fallback.has_glyph(ch))
            && self.cjk.glyph_id(ch).0 != 0
    }

    /// The face's full name, as its file gives it ("Liberation Sans").
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.font.name()
    }

    /// The size in pixels (the em height).
    #[must_use]
    pub fn px(&self) -> f32 {
        self.px
    }

    /// Pixels from the top of a line of text to its baseline.
    #[must_use]
    pub fn ascent(&self) -> i32 {
        self.ascent
    }

    /// Pixels from the top of a line to the bottom of its lowest descender.
    #[must_use]
    pub fn line_height(&self) -> i32 {
        self.ascent + self.descent
    }

    fn advance(&self, ch: char) -> f32 {
        if self.uses_cjk(ch) {
            // ab_glyph's scale is the font's height, not its em size (fontdue's px).
            let height = self.cjk.height_unscaled();
            let em = self
                .cjk
                .units_per_em()
                .map_or(self.px, |units| self.px * height / units);
            self.cjk
                .as_scaled(PxScale::from(em))
                .h_advance(self.cjk.glyph_id(ch))
                + self.letter_spacing
        } else {
            let face = self
                .fallback
                .as_ref()
                .filter(|fallback| !self.font.has_glyph(ch) && fallback.has_glyph(ch))
                .unwrap_or(&self.font);
            face.metrics(ch, self.px).advance_width + self.letter_spacing
        }
    }

    #[must_use]
    pub fn width(&self, text: &str) -> i32 {
        text.chars().map(|ch| self.advance(ch)).sum::<f32>().round() as i32
    }

    /// Draw `text` with its top at `top`, returning the advance in pixels.
    pub fn draw(
        &self,
        c: &mut Image,
        text: &str,
        x: i32,
        top: i32,
        color: [u8; 4],
        clip: Rect,
    ) -> i32 {
        self.cover(text, x, top, clip, 1, |px, py, cov| {
            c.put(px, py, blend(c.get(px, py), color, cov));
        })
    }

    /// Like [`TtfFont::draw`], on a skin canvas: positions, sizes and the advance are in skin
    /// pixels, and the glyphs are drawn at the canvas's density, so a denser canvas has sharper
    /// text laid out the same way.
    pub fn draw_canvas(
        &self,
        c: &mut Canvas,
        text: &str,
        x: i32,
        top: i32,
        color: [u8; 4],
        clip: Rect,
    ) -> i32 {
        let k = c.density().get();
        let image = c.image_mut();
        self.cover(text, x, top, clip, k, |px, py, cov| {
            image.put(px, py, blend(image.get(px, py), color, cov));
        })
    }

    /// Lay out `text` with its top at `top` and rasterise it `k` times larger, calling `plot`
    /// with the position and coverage of every touched pixel inside `clip`, both in pixels a
    /// `k`th of a layout pixel wide. Returns the advance in layout pixels.
    fn cover(
        &self,
        text: &str,
        x: i32,
        top: i32,
        clip: Rect,
        k: i32,
        mut plot: impl FnMut(i32, i32, u8),
    ) -> i32 {
        let scale = k as f32;
        let size = self.px * scale;
        let clip = clip.scaled(k);
        let baseline = (top + self.ascent).saturating_mul(k);
        let mut pen = x as f32;
        for ch in text.chars() {
            if self.uses_cjk(ch) {
                let em = self
                    .cjk
                    .units_per_em()
                    .map_or(size, |units| size * self.cjk.height_unscaled() / units);
                let glyph = self.cjk.glyph_id(ch).with_scale_and_position(
                    PxScale::from(em),
                    point(pen * scale, baseline as f32),
                );
                if let Some(outlined) = self.cjk.outline_glyph(glyph) {
                    let bounds = outlined.px_bounds();
                    let (ox, oy) = (bounds.min.x as i32, bounds.min.y as i32);
                    outlined.draw(|gx, gy, cov| {
                        // fontdue's coverage is 0..=255.
                        let cov = (cov * 255.0).round().clamp(0.0, 255.0) as u8;
                        let px = ox + gx as i32;
                        let py = oy + gy as i32;
                        if cov > 0 && clip.contains(px, py) {
                            plot(px, py, cov);
                        }
                    });
                }
            } else {
                let face = self
                    .fallback
                    .as_ref()
                    .filter(|fallback| !self.font.has_glyph(ch) && fallback.has_glyph(ch))
                    .unwrap_or(&self.font);
                let (m, bitmap) = face.rasterize(ch, size);
                let gx = (pen * scale).round() as i32 + m.xmin;
                let gy = baseline - m.ymin - m.height as i32;
                for yy in 0..m.height {
                    for xx in 0..m.width {
                        let cov = bitmap[yy * m.width + xx];
                        if cov == 0 {
                            continue;
                        }
                        let px = gx + xx as i32;
                        let py = gy + yy as i32;
                        if clip.contains(px, py) {
                            plot(px, py, cov);
                        }
                    }
                }
            }
            pen += self.advance(ch);
        }
        pen.round() as i32 - x
    }
}

fn blend(dst: [u8; 4], src: [u8; 4], cov: u8) -> [u8; 4] {
    let a = cov as u32;
    let mix = |d: u8, s: u8| ((d as u32 * (255 - a) + s as u32 * a) / 255) as u8;
    [
        mix(dst[0], src[0]),
        mix(dst[1], src[1]),
        mix(dst[2], src[2]),
        255,
    ]
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// The bounding box of the pixels `draw` changes on a blank canvas of `density`, in image
    /// pixels, and the advance it returns.
    fn drawn_box(font: &TtfFont, text: &str, density: u8) -> (Rect, i32) {
        let density = crate::canvas::Density::new(density).unwrap();
        let mut c = Canvas::new(80, 20, density);
        let clip = c.bounds();
        let advance = font.draw_canvas(&mut c, text, 5, 4, [255, 255, 255, 255], clip);
        let img = c.image();
        let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for y in 0..img.h {
            for x in 0..img.w {
                if img.get(x, y) != [0, 0, 0, 0] {
                    (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
                }
            }
        }
        (Rect::new(x0, y0, x1 - x0 + 1, y1 - y0 + 1), advance)
    }

    /// The total coverage `font` draws for `text`, a fingerprint that distinguishes glyph shapes.
    fn drawn_ink(font: &TtfFont, text: &str) -> u64 {
        let mut c = Canvas::new(80, 20, crate::canvas::Density::new(1).unwrap());
        let clip = c.bounds();
        font.draw_canvas(&mut c, text, 5, 4, [255, 255, 255, 255], clip);
        let img = c.image();
        (0..img.h)
            .flat_map(|y| (0..img.w).map(move |x| img.get(x, y)[0] as u64))
            .fold(0, |acc, v| acc.wrapping_mul(131).wrapping_add(v))
    }

    #[test]
    fn denser_canvases_draw_the_same_text_layout_with_finer_pixels() {
        let font = TtfFont::load_default(TtfFont::DEFAULT_PX);
        let (one, advance) = drawn_box(&font, "Llama 2.91", 1);
        let (three, advance3) = drawn_box(&font, "Llama 2.91", 3);
        assert_eq!(
            advance, advance3,
            "the advance is in skin pixels at any density"
        );
        assert!(
            three.w > one.w * 2 && three.h > one.h * 2,
            "{one:?} vs {three:?}"
        );
        // The text lands within a skin pixel of where it does at density 1.
        for (a, b) in [
            (one.x, three.x),
            (one.y, three.y),
            (one.right(), three.right()),
            (one.bottom(), three.bottom()),
        ] {
            assert!((a * 3 - b).abs() <= 3, "{one:?} vs {three:?}");
        }
    }

    #[test]
    fn glyph_lookup_is_case_insensitive_and_falls_back_to_space() {
        assert_eq!(glyph_pos('a'), glyph_pos('A'));
        assert_eq!(glyph_pos('A'), (0, 0));
        assert_eq!(glyph_pos('0'), (0, 1));
        assert_eq!(glyph_pos(':'), (12, 1));
        assert_eq!(glyph_pos('?'), (3, 2));
        assert_eq!(glyph_pos('€'), glyph_pos(' '));
    }

    #[test]
    fn bitmap_width_is_five_pixels_per_character() {
        assert_eq!(bitmap_text_width("abc"), 15);
        assert_eq!(bitmap_text_width(""), 0);
    }

    #[test]
    fn the_built_in_symbol_font_draws_the_mac_key_symbols_the_menu_font_lacks() {
        let plain = || TtfFont::built_in(SANS, 12.0, 0.0);
        let font = plain().with_symbols(Style::Mac.symbols());
        assert!(font.fallback.is_some(), "the menu font lacks them");
        for &ch in Style::Mac.symbols() {
            assert!(font.fallback.as_ref().unwrap().has_glyph(ch), "{ch}");
            assert!(!font.uses_cjk(ch), "{ch}");
        }
        assert!(!font.uses_cjk('A'), "letters stay in the menu font");
        assert!(font.uses_cjk('中'), "Chinese falls back to the CJK font");
        let resized = font.resized(18.0);
        assert!(resized.fallback.is_some());
        let font = plain().with_symbols(Style::Windows.symbols());
        assert!(font.fallback.is_none(), "no symbols, no fallback");
        // The menus get the fallback where shortcuts are written with symbols (macOS).
        let menu = TtfFont::load_menu(12.0);
        assert_eq!(
            menu.fallback.is_some(),
            !Style::CURRENT.symbols().is_empty()
        );
    }

    #[test]
    fn every_built_in_font_can_be_drawn() {
        for &(family, bytes) in BUILT_IN {
            let font = TtfFont::built_in(bytes, TtfFont::DEFAULT_PX, 0.0);
            assert!(font.name().is_some(), "{family}");
            assert!(font.line_height() > 0, "{family}");
        }
    }

    #[test]
    fn chinese_titles_are_drawn_with_the_built_in_cjk_font() {
        let font = TtfFont::load_default(TtfFont::DEFAULT_PX);
        assert!(!font.font.has_glyph('孙'), "Liberation Sans has no CJK");
        assert!(font.uses_cjk('孙'));
        assert!(!font.uses_cjk('A'), "letters stay in the playlist font");
        assert!(
            !font.uses_cjk('-'),
            "punctuation stays in the playlist font"
        );
        // One CJK glyph is 9 px wide at 9 px, plus the playlist's half-pixel spacing.
        assert_eq!(font.width("孙"), 10);
        assert_eq!(font.width("孙燕姿"), 29);
        let (sun, advance) = drawn_box(&font, "孙", 1);
        assert_eq!(advance, 10);
        assert!(
            sun.w >= 7 && sun.w <= 10 && sun.h >= 7 && sun.h <= 10,
            "a CJK glyph is drawn at 9 px: {sun:?}"
        );
        assert_ne!(
            drawn_ink(&font, "孙"),
            drawn_ink(&font, "燕"),
            "different characters draw different shapes"
        );
        // Canvas density scales the CJK glyphs like the other fonts.
        let (sun3, advance3) = drawn_box(&font, "孙", 3);
        assert_eq!(advance3, 10, "the advance is in skin pixels at any density");
        assert!(
            sun3.w > sun.w * 2 && sun3.h > sun.h * 2,
            "{sun:?} vs {sun3:?}"
        );
        // The menus' font gets the same CJK glyphs.
        let menu = TtfFont::load_menu(12.0);
        assert!(menu.uses_cjk('天'));
        let (menu_box, menu_advance) = drawn_box(&menu, "天", 1);
        assert!(menu_box.w > 0 && menu_box.h > 0, "{menu_box:?}");
        assert_eq!(menu_advance, menu.width("天"));
    }

    #[test]
    fn the_skins_font_gets_its_built_in_stand_in_whatever_its_case() {
        let px = TtfFont::DEFAULT_PX;
        for (family, face) in [
            ("Arial", "Liberation Sans"),
            (" arial ", "Liberation Sans"),
            ("COURIER NEW", "Liberation Mono"),
            ("Times New Roman", "Liberation Serif"),
            ("liberation serif", "Liberation Serif"),
            ("tahoma", "Tahoma"),
            ("DejaVu Sans", "DejaVu Sans"),
        ] {
            let font = TtfFont::load_playlist(family, px);
            assert_eq!(font.name(), Some(face), "{family:?}");
            assert_eq!(font.letter_spacing, TtfFont::PLAYLIST_SPACING);
        }
        let menu = TtfFont::load_menu(12.0);
        assert_eq!(menu.name(), Some("Liberation Sans"));
        assert_eq!(menu.letter_spacing, 0.0);
    }

    #[test]
    fn a_font_that_is_not_built_in_gets_the_default() {
        let px = TtfFont::DEFAULT_PX;
        let default = TtfFont::load_default(px);
        assert_eq!(default.name(), Some("Liberation Sans"));
        for family in ["", "No Such Font 12345", "Broadway"] {
            let font = TtfFont::load_playlist(family, px);
            assert_eq!(font.name(), default.name(), "{family:?}");
        }
    }

    #[test]
    fn blend_is_a_linear_mix() {
        assert_eq!(
            blend([0, 0, 0, 255], [255, 255, 255, 255], 0),
            [0, 0, 0, 255]
        );
        assert_eq!(
            blend([0, 0, 0, 255], [255, 255, 255, 255], 255),
            [255, 255, 255, 255]
        );
        assert_eq!(blend([0, 0, 0, 255], [200, 100, 0, 255], 51)[0], 40);
    }
}
