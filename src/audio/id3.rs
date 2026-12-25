//! Reading the ISO-8859-1 text frames of a file's ID3v2 tag directly.
//!
//! symphonia decodes ISO-8859-1 frames by mapping the C1 control range 0x80-0x9F to
//! U+FFFD. Old Chinese tags that mark GBK bytes as ISO-8859-1 often contain those bytes,
//! so the original text is lost. This reader parses those frames from the file again and
//! decodes their bytes with [`decode_legacy_bytes`], so [`fill_lossy`] can replace the
//! values symphonia could not decode.

use std::borrow::Cow;
use std::fs::File;
use std::io::Read as _;
use std::path::Path;

use crate::legacy_text::decode_legacy_bytes;

use super::Tags;

/// The largest ID3v2 tag body read, to keep a damaged size from reading a whole file.
const MAX_TAG: usize = 16 * 1024 * 1024;

/// Reads the ISO-8859-1 text frames of `path`'s ID3v2 tag. Fields the file lacks are `None`.
pub(super) fn read(path: &Path) -> Tags {
    let mut tags = Tags::default();
    let Ok(mut file) = File::open(path) else {
        return tags;
    };
    let mut head = [0u8; 10];
    if file.read_exact(&mut head).is_err() || &head[..3] != b"ID3" {
        return tags;
    }
    let version = head[3];
    if !(2..=4).contains(&version) {
        return tags;
    }
    let flags = head[5];
    let size = syncsafe(&head[6..10]).min(MAX_TAG as u32) as usize;
    let mut body = Vec::with_capacity(size);
    if file.take(size as u64).read_to_end(&mut body).is_err() || body.is_empty() {
        return tags;
    }
    let body = if flags & 0x80 != 0 {
        Cow::Owned(remove_unsync(&body))
    } else {
        Cow::Borrowed(body.as_slice())
    };
    let mut offset = 0usize;
    if flags & 0x40 != 0 && version >= 3 {
        if body.len() < 4 {
            return tags;
        }
        offset = if version == 3 {
            be32(&body[..4]) as usize + 4
        } else {
            syncsafe(&body[..4]) as usize
        };
    }
    let id_len = if version == 2 { 3 } else { 4 };
    let header_len = if version == 2 { 6 } else { 10 };
    while offset + header_len <= body.len() {
        let Some(id) = std::str::from_utf8(&body[offset..offset + id_len]).ok() else {
            break;
        };
        if !id.bytes().all(|b| b.is_ascii_alphanumeric()) || id.starts_with('0') {
            break;
        }
        let size = match version {
            2 => {
                (usize::from(body[offset + 3]) << 16)
                    | (usize::from(body[offset + 4]) << 8)
                    | usize::from(body[offset + 5])
            }
            3 => be32(&body[offset + 4..offset + 8]) as usize,
            _ => syncsafe(&body[offset + 4..offset + 8]) as usize,
        };
        let start = offset + header_len;
        let Some(end) = start.checked_add(size) else {
            break;
        };
        if size == 0 || end > body.len() {
            break;
        }
        let frame_flags = if version == 2 {
            0
        } else {
            (u16::from(body[offset + 8]) << 8) | u16::from(body[offset + 9])
        };
        offset = end;
        // Compression and encryption are not handled; such frames are skipped.
        let mut payload = &body[start..end];
        if version == 3 {
            if frame_flags & 0x00C0 != 0 {
                continue;
            }
            if frame_flags & 0x0020 != 0 {
                payload = payload.get(1..).unwrap_or_default();
            }
        } else if version == 4 {
            if frame_flags & 0x000C != 0 {
                continue;
            }
            if frame_flags & 0x0040 != 0 {
                payload = payload.get(1..).unwrap_or_default();
            }
            if frame_flags & 0x0001 != 0 {
                payload = payload.get(4..).unwrap_or_default();
            }
            if frame_flags & 0x0002 != 0 {
                let unsynced = remove_unsync(payload);
                decode_frame(id, &unsynced, &mut tags);
                continue;
            }
        }
        decode_frame(id, payload, &mut tags);
    }
    tags
}

fn decode_frame(id: &str, payload: &[u8], tags: &mut Tags) {
    let value = match id {
        "TIT2" | "TT2" => decode_text(payload).map(|v| (&mut tags.title, v)),
        "TPE1" | "TP1" => decode_text(payload).map(|v| (&mut tags.artist, v)),
        "TALB" | "TAL" => decode_text(payload).map(|v| (&mut tags.album, v)),
        "TCON" | "TCO" => decode_text(payload).map(|v| (&mut tags.genre, v)),
        "TYER" | "TDRC" | "TYE" => decode_text(payload).map(|v| (&mut tags.year, v)),
        "COMM" | "COM" => decode_comment(payload).map(|v| (&mut tags.comment, v)),
        _ => None,
    };
    if let Some((slot, value)) = value
        && slot.is_none()
    {
        *slot = Some(value);
    }
}

/// Replaces fields of `tags` that symphonia could not decode (they hold U+FFFD) with those
/// read directly by [`read`], and fills fields symphonia left empty. Returns whether any
/// field changed.
pub(super) fn fill_lossy(raw: &Tags, tags: &mut Tags) -> bool {
    let mut changed = false;
    for (slot, value) in [
        (&mut tags.title, &raw.title),
        (&mut tags.artist, &raw.artist),
        (&mut tags.album, &raw.album),
        (&mut tags.genre, &raw.genre),
        (&mut tags.comment, &raw.comment),
        (&mut tags.year, &raw.year),
    ] {
        let Some(value) = value else {
            continue;
        };
        let lossy = slot.as_deref().is_some_and(|s| s.contains('\u{FFFD}'));
        if (lossy || slot.is_none()) && slot.as_deref() != Some(value.as_str()) {
            *slot = Some(value.clone());
            changed = true;
        }
    }
    changed
}

/// A text frame whose first byte says ISO-8859-1, decoded from its bytes.
fn decode_text(payload: &[u8]) -> Option<String> {
    let (&encoding, rest) = payload.split_first()?;
    if encoding != 0 {
        return None;
    }
    let end = rest.iter().position(|&b| b == 0).unwrap_or(rest.len());
    let text = decode_legacy_bytes(&rest[..end]);
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// A comment frame: encoding, three-byte language, a null-terminated description, then the
/// text.
fn decode_comment(payload: &[u8]) -> Option<String> {
    let (&encoding, rest) = payload.split_first()?;
    if encoding != 0 || rest.len() < 3 {
        return None;
    }
    let rest = &rest[3..];
    let description_end = rest.iter().position(|&b| b == 0)?;
    let text = &rest[description_end + 1..];
    let end = text.iter().position(|&b| b == 0).unwrap_or(text.len());
    let text = decode_legacy_bytes(&text[..end]);
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn syncsafe(bytes: &[u8]) -> u32 {
    bytes
        .iter()
        .take(4)
        .fold(0u32, |n, &b| (n << 7) | u32::from(b & 0x7F))
}

fn be32(bytes: &[u8]) -> u32 {
    u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

/// Undoes ID3v2 unsynchronisation: `FF 00` becomes `FF`.
fn remove_unsync(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        out.push(bytes[i]);
        if bytes[i] == 0xFF && bytes.get(i + 1) == Some(&0x00) {
            i += 2;
        } else {
            i += 1;
        }
    }
    out
}
