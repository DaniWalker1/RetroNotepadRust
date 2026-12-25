//! Detección y serialización de codificaciones y saltos de línea idéntica al
//! Bloc de notas de Windows 10 (UTF-8, UTF-8 con BOM, UTF-16 LE, UTF-16 BE, ANSI)
//! y formatos de fin de línea (Windows CRLF, Unix LF, Macintosh CR).

use std::fs;
use std::io;
use std::path::Path;

use encoding_rs::WINDOWS_1252;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    Windows,
    Unix,
    Macintosh,
}

impl LineEnding {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Windows => "Windows (CRLF)",
            Self::Unix => "Unix (LF)",
            Self::Macintosh => "Macintosh (CR)",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Windows => "\r\n",
            Self::Unix => "\n",
            Self::Macintosh => "\r",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentEncoding {
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
    Ansi,
}

impl DocumentEncoding {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Utf8Bom => "UTF-8 con BOM",
            Self::Utf16Le => "UTF-16 LE",
            Self::Utf16Be => "UTF-16 BE",
            Self::Ansi => "ANSI",
        }
    }
}

#[derive(Debug, Clone)]
pub struct LoadedDocument {
    /// Texto normalizado a `\n` internamente para edición consistente.
    pub content: String,
    pub encoding: DocumentEncoding,
    pub line_ending: LineEnding,
    /// `true` si el archivo empieza con `.LOG` (función clásica de Notepad).
    pub is_dot_log: bool,
}

pub fn read_document(path: &Path) -> io::Result<LoadedDocument> {
    let bytes = fs::read(path)?;
    Ok(decode_bytes(&bytes))
}

pub fn decode_bytes(bytes: &[u8]) -> LoadedDocument {
    let (raw_text, encoding) = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        let text = String::from_utf8_lossy(&bytes[3..]).into_owned();
        (text, DocumentEncoding::Utf8Bom)
    } else if bytes.starts_with(&[0xFF, 0xFE]) {
        let text = decode_utf16(&bytes[2..], true);
        (text, DocumentEncoding::Utf16Le)
    } else if bytes.starts_with(&[0xFE, 0xFF]) {
        let text = decode_utf16(&bytes[2..], false);
        (text, DocumentEncoding::Utf16Be)
    } else if let Ok(valid_utf8) = std::str::from_utf8(bytes) {
        (valid_utf8.to_owned(), DocumentEncoding::Utf8)
    } else {
        let (decoded, _, _) = WINDOWS_1252.decode(bytes);
        (decoded.into_owned(), DocumentEncoding::Ansi)
    };

    let line_ending = detect_line_ending(&raw_text);
    let content = normalize_to_lf(&raw_text);
    let is_dot_log = content == ".LOG" || content.starts_with(".LOG\n");

    LoadedDocument {
        content,
        encoding,
        line_ending,
        is_dot_log,
    }
}

pub fn write_document(
    path: &Path,
    content_lf: &str,
    encoding: DocumentEncoding,
    line_ending: LineEnding,
) -> io::Result<()> {
    let bytes = encode_bytes(content_lf, encoding, line_ending);
    fs::write(path, bytes)
}

pub fn encode_bytes(
    content_lf: &str,
    encoding: DocumentEncoding,
    line_ending: LineEnding,
) -> Vec<u8> {
    let normalized = normalize_line_endings(content_lf, line_ending);

    match encoding {
        DocumentEncoding::Utf8 => normalized.into_bytes(),
        DocumentEncoding::Utf8Bom => {
            let mut out = Vec::with_capacity(3 + normalized.len());
            out.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
            out.extend_from_slice(normalized.as_bytes());
            out
        }
        DocumentEncoding::Utf16Le => {
            let mut out = Vec::with_capacity(2 + normalized.len() * 2);
            out.extend_from_slice(&[0xFF, 0xFE]);
            for unit in normalized.encode_utf16() {
                out.extend_from_slice(&unit.to_le_bytes());
            }
            out
        }
        DocumentEncoding::Utf16Be => {
            let mut out = Vec::with_capacity(2 + normalized.len() * 2);
            out.extend_from_slice(&[0xFE, 0xFF]);
            for unit in normalized.encode_utf16() {
                out.extend_from_slice(&unit.to_be_bytes());
            }
            out
        }
        DocumentEncoding::Ansi => {
            let (cow, _, _) = WINDOWS_1252.encode(&normalized);
            cow.into_owned()
        }
    }
}

fn decode_utf16(bytes: &[u8], little_endian: bool) -> String {
    let mut units = Vec::with_capacity(bytes.len() / 2);
    let mut chunks = bytes.chunks_exact(2);
    for pair in &mut chunks {
        let u = if little_endian {
            u16::from_le_bytes([pair[0], pair[1]])
        } else {
            u16::from_be_bytes([pair[0], pair[1]])
        };
        units.push(u);
    }
    String::from_utf16_lossy(&units)
}

pub fn detect_line_ending(text: &str) -> LineEnding {
    if text.is_empty() {
        return LineEnding::Windows;
    }

    let mut crlf = 0usize;
    let mut lf = 0usize;
    let mut cr = 0usize;

    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                crlf += 1;
                i += 2;
                continue;
            } else {
                cr += 1;
            }
        } else if bytes[i] == b'\n' {
            lf += 1;
        }
        i += 1;
    }

    if crlf >= lf && crlf >= cr && crlf > 0 {
        LineEnding::Windows
    } else if lf > crlf && lf >= cr {
        LineEnding::Unix
    } else if cr > crlf && cr > lf {
        LineEnding::Macintosh
    } else {
        LineEnding::Windows
    }
}

pub fn normalize_to_lf(text: &str) -> String {
    normalize_line_endings(text, LineEnding::Unix)
}

pub fn normalize_line_endings(text: &str, target: LineEnding) -> String {
    if text.is_empty() {
        return String::new();
    }

    let sep = target.as_str();
    let mut out = String::with_capacity(text.len() + 32);
    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push_str(sep);
        } else if c == '\n' {
            out.push_str(sep);
        } else {
            out.push(c);
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_all_encodings_and_line_endings() {
        let sample = "Hola mundo\nLínea con acentos: áéíóú ñ\nFin";
        let encodings = [
            DocumentEncoding::Utf8,
            DocumentEncoding::Utf8Bom,
            DocumentEncoding::Utf16Le,
            DocumentEncoding::Utf16Be,
            DocumentEncoding::Ansi,
        ];
        let endings = [LineEnding::Windows, LineEnding::Unix, LineEnding::Macintosh];

        for enc in encodings {
            for ending in endings {
                let raw = encode_bytes(sample, enc, ending);
                let loaded = decode_bytes(&raw);
                assert_eq!(loaded.content, sample);
                assert_eq!(loaded.line_ending, ending);
                // Para ANSI con caracteres latinos (no UTF-8 válidos), debe detectar ANSI
                assert_eq!(loaded.encoding, enc);
            }
        }
    }

    #[test]
    fn detects_dot_log_header() {
        let doc = decode_bytes(b".LOG\r\nPrimera entrada");
        assert!(doc.is_dot_log);
        assert_eq!(doc.line_ending, LineEnding::Windows);
    }
}
