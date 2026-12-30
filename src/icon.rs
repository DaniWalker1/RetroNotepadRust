//! Decodificador seguro de archivos `.ico` en Rust puro (sin `unsafe`).
//! Soporta iconos BMP de 4 bits (paleta de 16 colores + máscara AND, como el
//! icono clásico de Bloc de notas de Windows 10), 24 bits y 32 bits RGBA.

use eframe::egui;

const EMBEDDED_ICO: &[u8] = include_bytes!("../app.ico");

#[derive(Clone)]
pub struct DecodedIcon {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

impl DecodedIcon {
    pub fn to_egui_icon_data(&self) -> egui::IconData {
        egui::IconData {
            rgba: self.rgba.clone(),
            width: self.width,
            height: self.height,
        }
    }

    pub fn to_color_image(&self) -> egui::ColorImage {
        egui::ColorImage::from_rgba_unmultiplied(
            [self.width as usize, self.height as usize],
            &self.rgba,
        )
    }
}

pub fn load_embedded_icon() -> DecodedIcon {
    decode_ico(EMBEDDED_ICO).unwrap_or_else(fallback_notepad_icon)
}

fn read_u16_le(data: &[u8], offset: usize) -> Option<u16> {
    let bytes: [u8; 2] = data.get(offset..offset + 2)?.try_into().ok()?;
    Some(u16::from_le_bytes(bytes))
}

fn read_u32_le(data: &[u8], offset: usize) -> Option<u32> {
    let bytes: [u8; 4] = data.get(offset..offset + 4)?.try_into().ok()?;
    Some(u32::from_le_bytes(bytes))
}

fn read_i32_le(data: &[u8], offset: usize) -> Option<i32> {
    let bytes: [u8; 4] = data.get(offset..offset + 4)?.try_into().ok()?;
    Some(i32::from_le_bytes(bytes))
}

pub fn decode_ico(data: &[u8]) -> Option<DecodedIcon> {
    if data.len() < 22 {
        return None;
    }
    let reserved = read_u16_le(data, 0)?;
    let icon_type = read_u16_le(data, 2)?;
    let count = read_u16_le(data, 4)?;
    if reserved != 0 || icon_type != 1 || count == 0 {
        return None;
    }

    let entry_offset = 6usize;
    let entry_w = match *data.get(entry_offset)? {
        0 => 256u32,
        w => u32::from(w),
    };
    let entry_h = match *data.get(entry_offset + 1)? {
        0 => 256u32,
        h => u32::from(h),
    };
    let img_size = read_u32_le(data, entry_offset + 8)? as usize;
    let img_offset = read_u32_le(data, entry_offset + 12)? as usize;

    let img = data.get(img_offset..img_offset.checked_add(img_size)?)?;
    if img.len() < 40 {
        return None;
    }

    let header_size = read_u32_le(img, 0)? as usize;
    if header_size < 40 || img.len() < header_size {
        return None;
    }

    let bmp_w = read_i32_le(img, 4)?.unsigned_abs();
    let bmp_h_total = read_i32_le(img, 8)?.unsigned_abs();
    let bpp = read_u16_le(img, 14)?;
    let colors_used = read_u32_le(img, 32)?;

    let width = if bmp_w > 0 { bmp_w } else { entry_w };
    let height = if bmp_h_total >= 2 {
        bmp_h_total / 2
    } else {
        entry_h
    };

    if width == 0 || height == 0 || width > 256 || height > 256 {
        return None;
    }

    let mut rgba = vec![0u8; (width * height * 4) as usize];

    match bpp {
        4 => {
            let palette_len = if colors_used == 0 {
                16
            } else {
                colors_used as usize
            };
            let palette_bytes = palette_len * 4;
            let palette_slice = img.get(header_size..header_size + palette_bytes)?;

            let xor_offset = header_size + palette_bytes;
            let xor_stride = ((width as usize) * 4).div_ceil(32) * 4;
            let xor_size = xor_stride * (height as usize);
            let xor_data = img.get(xor_offset..xor_offset + xor_size)?;

            let and_offset = xor_offset + xor_size;
            let and_stride = (width as usize).div_ceil(32) * 4;
            let and_data = img.get(and_offset..);

            for y in 0..height as usize {
                let src_row = (height as usize - 1) - y;
                for x in 0..width as usize {
                    let byte_idx = src_row * xor_stride + (x / 2);
                    let packed = *xor_data.get(byte_idx)?;
                    let color_idx = if x % 2 == 0 {
                        (packed >> 4) as usize
                    } else {
                        (packed & 0x0F) as usize
                    };

                    let p = color_idx.min(palette_len.saturating_sub(1)) * 4;
                    let b = *palette_slice.get(p)?;
                    let g = *palette_slice.get(p + 1)?;
                    let r = *palette_slice.get(p + 2)?;

                    let transparent = and_data
                        .and_then(|and_buf| {
                            let b_and = *and_buf.get(src_row * and_stride + (x / 8))?;
                            Some(((b_and >> (7 - (x % 8))) & 1) != 0)
                        })
                        .unwrap_or(false);

                    let out = (y * width as usize + x) * 4;
                    rgba[out] = r;
                    rgba[out + 1] = g;
                    rgba[out + 2] = b;
                    rgba[out + 3] = if transparent { 0 } else { 255 };
                }
            }
        }
        24 => {
            let xor_offset = header_size;
            let xor_stride = ((width as usize) * 24).div_ceil(32) * 4;
            let xor_size = xor_stride * (height as usize);
            let xor_data = img.get(xor_offset..xor_offset + xor_size)?;

            let and_offset = xor_offset + xor_size;
            let and_stride = (width as usize).div_ceil(32) * 4;
            let and_data = img.get(and_offset..);

            for y in 0..height as usize {
                let src_row = (height as usize - 1) - y;
                for x in 0..width as usize {
                    let p = src_row * xor_stride + x * 3;
                    let b = *xor_data.get(p)?;
                    let g = *xor_data.get(p + 1)?;
                    let r = *xor_data.get(p + 2)?;

                    let transparent = and_data
                        .and_then(|and_buf| {
                            let b_and = *and_buf.get(src_row * and_stride + (x / 8))?;
                            Some(((b_and >> (7 - (x % 8))) & 1) != 0)
                        })
                        .unwrap_or(false);

                    let out = (y * width as usize + x) * 4;
                    rgba[out] = r;
                    rgba[out + 1] = g;
                    rgba[out + 2] = b;
                    rgba[out + 3] = if transparent { 0 } else { 255 };
                }
            }
        }
        32 => {
            let xor_offset = header_size;
            let xor_stride = (width as usize) * 4;
            let xor_size = xor_stride * (height as usize);
            let xor_data = img.get(xor_offset..xor_offset + xor_size)?;

            for y in 0..height as usize {
                let src_row = (height as usize - 1) - y;
                for x in 0..width as usize {
                    let p = src_row * xor_stride + x * 4;
                    let b = *xor_data.get(p)?;
                    let g = *xor_data.get(p + 1)?;
                    let r = *xor_data.get(p + 2)?;
                    let a = *xor_data.get(p + 3)?;

                    let out = (y * width as usize + x) * 4;
                    rgba[out] = r;
                    rgba[out + 1] = g;
                    rgba[out + 2] = b;
                    rgba[out + 3] = a;
                }
            }
        }
        _ => return None,
    }

    Some(DecodedIcon {
        rgba,
        width,
        height,
    })
}

fn fallback_notepad_icon() -> DecodedIcon {
    // Icono procedural 32x32 estilo libreta azul/blanca de Windows 10 en caso de respaldo.
    let width = 32u32;
    let height = 32u32;
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;
            if (4..28).contains(&x) && (3..30).contains(&y) {
                let is_header = y < 9;
                let is_border = x == 4 || x == 27 || y == 3 || y == 29;
                let is_line = !is_header && y % 4 == 1 && (7..25).contains(&x);
                let color = if is_border {
                    [0x10, 0x5E, 0x8A, 0xFF]
                } else if is_header {
                    [0x24, 0x8F, 0xCC, 0xFF]
                } else if is_line {
                    [0x9C, 0xC6, 0xDE, 0xFF]
                } else {
                    [0xFF, 0xFF, 0xFF, 0xFF]
                };
                rgba[idx..idx + 4].copy_from_slice(&color);
            }
        }
    }
    DecodedIcon {
        rgba,
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_embedded_windows_10_notepad_ico() {
        let icon = decode_ico(EMBEDDED_ICO).expect("app.ico debe decodificarse correctamente");
        assert_eq!(icon.width, 32);
        assert_eq!(icon.height, 32);
        assert_eq!(icon.rgba.len(), 32 * 32 * 4);
        assert!(icon.rgba.as_chunks::<4>().0.iter().any(|px| px[3] == 255));
    }
}
