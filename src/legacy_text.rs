//! Repairing legacy text from audio tags and playlists.
//!
//! Older MP3s commonly store GBK (Simplified Chinese) or Big5 (Traditional Chinese) bytes
//! in ID3v1 tags or in ID3v2 frames marked as ISO-8859-1, and some store UTF-8 bytes in
//! them. Decoding those bytes as ISO-8859-1 gives mojibake such as `Áº¾²Èã` for `梁静茹`.
//! [`repair_legacy_text`] recognises such text and recovers the original, and
//! [`decode_chinese`] decodes raw playlist bytes the same way.

use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::LazyLock;

use encoding_rs::{BIG5, GBK};

/// Repairs text that was decoded as ISO-8859-1 from GBK, Big5 or UTF-8 bytes.
///
/// Text that is already proper Unicode (Chinese characters, emoji, ...) and plain ASCII
/// are returned unchanged, as are accented Latin words that do not look like Chinese.
#[must_use]
pub fn repair_legacy_text(input: &str) -> Cow<'_, str> {
    if input.is_empty() {
        return Cow::Borrowed(input);
    }
    let mut bytes = Vec::with_capacity(input.len());
    let mut has_high = false;
    for c in input.chars() {
        let code = u32::from(c);
        // Real Unicode already: nothing was misread as a single byte.
        if code > 0xFF {
            return Cow::Borrowed(input);
        }
        if code >= 0x80 {
            has_high = true;
        }
        // The check above makes this fit.
        bytes.push(code as u8);
    }
    if !has_high {
        return Cow::Borrowed(input);
    }
    // UTF-8 bytes read as ISO-8859-1: strict UTF-8 is a strong signal.
    if let Ok(text) = std::str::from_utf8(&bytes)
        && !has_control(text)
        && !text.is_ascii()
    {
        return Cow::Owned(text.to_owned());
    }
    match decode_chinese(&bytes) {
        Some(text) => Cow::Owned(text),
        None => Cow::Borrowed(input),
    }
}

/// Decodes raw bytes of an ISO-8859-1 text field that may really hold UTF-8, GBK or Big5.
///
/// Bytes that fit none of those are returned as ISO-8859-1, as the tag declared.
#[must_use]
pub(crate) fn decode_legacy_bytes(bytes: &[u8]) -> Cow<'_, str> {
    if let Ok(text) = std::str::from_utf8(bytes)
        && !has_control(text)
    {
        return Cow::Borrowed(text);
    }
    if let Some(text) = decode_chinese(bytes) {
        return Cow::Owned(text);
    }
    Cow::Owned(bytes.iter().map(|&b| char::from(b)).collect())
}

/// Decodes `bytes` as GBK or Big5 when the result looks like Chinese text, returning `None`
/// when neither does (for example Windows-1252 text such as `café`).
pub(crate) fn decode_chinese(bytes: &[u8]) -> Option<String> {
    if bytes.is_empty() {
        return None;
    }
    let mut best: Option<(f64, String)> = None;
    for encoding in [GBK, BIG5] {
        let Some(text) = encoding.decode_without_bom_handling_and_without_replacement(bytes) else {
            continue;
        };
        let score = score_candidate(&text);
        if best.as_ref().is_none_or(|(top, _)| score > *top) {
            best = Some((score, text.into_owned()));
        }
    }
    let (score, text) = best?;
    let all_high = bytes.iter().all(|&b| b >= 0x80);
    if score >= 1.0 || (all_high && score > -1.0) {
        Some(text)
    } else {
        None
    }
}

fn has_control(text: &str) -> bool {
    text.chars().any(|c| {
        (c < ' ' && !matches!(c, '\t' | '\n' | '\r')) || ('\u{7F}'..='\u{9F}').contains(&c)
    })
}

fn is_han(c: char) -> bool {
    matches!(
        c,
        '\u{4E00}'..='\u{9FFF}' | '\u{3400}'..='\u{4DBF}' | '\u{F900}'..='\u{FAFF}'
    )
}

fn is_han_punct(c: char) -> bool {
    matches!(c, '\u{3000}'..='\u{303F}' | '\u{FF00}'..='\u{FFEF}')
}

/// The characters listed as common (level 1) by GB2312 and Big5. Decoding with the wrong
/// encoding mostly produces rare ideographs outside these ranges.
fn common_hanzi() -> &'static HashSet<char> {
    static COMMON: LazyLock<HashSet<char>> = LazyLock::new(|| {
        let mut set = HashSet::new();
        // GB2312 level 1: 16-55 区, bytes 0xB0A1 to 0xD7FE.
        for lead in 0xB0..=0xD7u8 {
            for trail in 0xA1..=0xFEu8 {
                let pair = [lead, trail];
                if let Some(text) = GBK.decode_without_bom_handling_and_without_replacement(&pair) {
                    set.extend(text.chars().filter(|&c| is_han(c)));
                }
            }
        }
        // Big5 level 1: bytes 0xA440 to 0xC67E.
        for lead in 0xA4..=0xC6u8 {
            for trail in (0x40..=0x7E).chain(0xA1..=0xFE) {
                let pair = [lead, trail];
                if let Some(text) = BIG5.decode_without_bom_handling_and_without_replacement(&pair)
                {
                    set.extend(text.chars().filter(|&c| is_han(c)));
                }
            }
        }
        set
    });
    &COMMON
}

/// Scores a decoding candidate. Higher is more plausible Chinese text.
fn score_candidate(text: &str) -> f64 {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return -100.0;
    }
    let common = common_hanzi();
    let mut score = 0.0;
    let mut han = 0usize;
    let mut common_count = 0usize;
    for (i, &c) in chars.iter().enumerate() {
        if is_han(c) {
            han += 1;
            if common.contains(&c) {
                common_count += 1;
                score += 2.0;
            } else {
                score -= 0.5;
            }
            // A lone ideograph wedged between Latin letters usually means the bytes were
            // not Chinese to begin with (e.g. "Björk" -> "Bj[han]k").
            if i > 0
                && i + 1 < chars.len()
                && chars[i - 1].is_ascii_alphabetic()
                && chars[i + 1].is_ascii_alphabetic()
            {
                score -= 4.0;
            }
        } else if is_han_punct(c) {
            score += 1.0;
        } else if c.is_ascii() {
            if matches!(c, '\t' | '\n' | '\r') {
                continue;
            }
            if c >= ' ' && c != '\u{7F}' {
                score += 0.05;
            } else {
                score -= 5.0;
            }
        } else if ('\u{80}'..='\u{9F}').contains(&c) {
            score -= 5.0;
        } else if c == '\u{FFFD}' {
            score -= 10.0;
        } else {
            score -= 2.0;
        }
    }
    if han == 0 {
        return -100.0;
    }
    if common_count == 0 {
        score -= 2.0;
    }
    score
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn gbk_mojibake_is_repaired() {
        assert_eq!(repair_legacy_text("Áº¾²Èã - ÄþÏÄ"), "梁静茹 - 宁夏");
        assert_eq!(repair_legacy_text("ÖìÓîÄþ"), "朱宇宁");
        assert_eq!(repair_legacy_text("´º¹âÕ§Ð¹"), "春光乍泄");
        assert_eq!(repair_legacy_text("ÌìºÚºÚ"), "天黑黑");
    }

    #[test]
    fn big5_mojibake_is_repaired() {
        assert_eq!(repair_legacy_text("¤Ñ¶Â¶Â"), "天黑黑");
        assert_eq!(repair_legacy_text("©PªN\u{AD}Û - ´¸¤Ñ"), "周杰倫 - 晴天");
    }

    #[test]
    fn utf8_bytes_read_as_iso8859_1_are_repaired() {
        assert_eq!(repair_legacy_text("æ±¤"), "汤");
        assert_eq!(repair_legacy_text("é\u{9F}³ä¹\u{90}"), "音乐");
    }

    #[test]
    fn proper_text_is_left_alone() {
        for text in [
            "Café",
            "Björk",
            "Ünïcödé",
            "Dvořák",
            "Señor",
            "Mötley Crüe",
            "梁静茹 - 宁夏",
            "T-ara (티아라) - Day By Day",
            "Plain ASCII",
        ] {
            assert_eq!(repair_legacy_text(text), text, "{text}");
        }
    }

    #[test]
    fn raw_iso8859_1_bytes_decode_as_utf8_gbk_or_latin1() {
        assert_eq!(decode_legacy_bytes(b"\xcc\xd5\x86\xb4"), "陶喆");
        assert_eq!(decode_legacy_bytes(b"\xc3\xa9"), "é");
        assert_eq!(decode_legacy_bytes(b"caf\xe9"), "café");
    }

    #[test]
    fn chinese_playlist_bytes_decode_but_windows_1252_does_not() {
        assert_eq!(
            decode_chinese(b"\xc1\xba\xbe\xb2\xc8\xe3 - \xc4\xfe\xcf\xc4").as_deref(),
            Some("梁静茹 - 宁夏")
        );
        assert_eq!(decode_chinese(b"caf\xE9 \x93hi\x94 \x80"), None);
        assert_eq!(decode_chinese(b"Bj\xF6rk"), None);
    }
}
