//! Motor de búsqueda, reemplazo y cálculo de posición (Lín., Col.) e "Ir a la línea".
//! Opera sobre índices de caracteres Unicode (100% seguro, sin `unsafe`).

/// Convierte un índice de carácter (`char_idx`) a desplazamiento en bytes válido.
pub fn char_to_byte_index(text: &str, char_idx: usize) -> usize {
    if char_idx == 0 {
        return 0;
    }
    text.char_indices()
        .nth(char_idx)
        .map(|(byte_idx, _)| byte_idx)
        .unwrap_or(text.len())
}

/// Calcula `(linea_1_based, columna_1_based)` a partir del índice de carácter del cursor.
pub fn line_col_from_char_index(text: &str, char_idx: usize) -> (usize, usize) {
    let mut line = 1usize;
    let mut col = 1usize;

    for (idx, ch) in text.chars().enumerate() {
        if idx >= char_idx {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }

    (line, col)
}

/// Devuelve el número total de líneas del documento (mínimo 1).
pub fn total_lines(text: &str) -> usize {
    text.chars().filter(|&c| c == '\n').count() + 1
}

/// Devuelve el índice de carácter donde comienza una línea (1-based).
pub fn char_index_of_line(text: &str, target_line_1_based: usize) -> Option<usize> {
    if target_line_1_based == 0 {
        return None;
    }
    if target_line_1_based == 1 {
        return Some(0);
    }

    let mut current_line = 1usize;
    for (idx, ch) in text.chars().enumerate() {
        if ch == '\n' {
            current_line += 1;
            if current_line == target_line_1_based {
                return Some(idx + 1);
            }
        }
    }
    None
}

/// Resultado de búsqueda en índices de caracteres `[start_char, end_char)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchMatch {
    pub start_char: usize,
    pub end_char: usize,
}

/// Busca `query` dentro de `text` respetando dirección (`search_down`),
/// sensibilidad a mayúsculas (`match_case`) y ajuste alrededor (`wrap_around`).
pub fn find_next(
    text: &str,
    query: &str,
    selection_start: usize,
    selection_end: usize,
    match_case: bool,
    wrap_around: bool,
    search_down: bool,
) -> Option<SearchMatch> {
    if text.is_empty() || query.is_empty() {
        return None;
    }

    let hay_chars: Vec<char> = text.chars().collect();
    let needle_chars: Vec<char> = query.chars().collect();
    if needle_chars.len() > hay_chars.len() {
        return None;
    }

    let hay_cmp: Vec<char> = if match_case {
        hay_chars.clone()
    } else {
        hay_chars
            .iter()
            .map(|c| c.to_lowercase().next().unwrap_or(*c))
            .collect()
    };
    let needle_cmp: Vec<char> = if match_case {
        needle_chars.clone()
    } else {
        needle_chars
            .iter()
            .map(|c| c.to_lowercase().next().unwrap_or(*c))
            .collect()
    };

    let n_len = needle_cmp.len();
    let max_start = hay_cmp.len() - n_len;

    if search_down {
        let start_from = selection_end.min(hay_cmp.len());
        if start_from <= max_start {
            for pos in start_from..=max_start {
                if hay_cmp[pos..pos + n_len] == needle_cmp[..] {
                    return Some(SearchMatch {
                        start_char: pos,
                        end_char: pos + n_len,
                    });
                }
            }
        }
        if wrap_around {
            let wrap_limit = start_from.min(max_start + 1);
            for pos in 0..wrap_limit {
                if hay_cmp[pos..pos + n_len] == needle_cmp[..] {
                    return Some(SearchMatch {
                        start_char: pos,
                        end_char: pos + n_len,
                    });
                }
            }
        }
    } else {
        // Búsqueda hacia arriba
        let sel_min = selection_start.min(selection_end);
        if sel_min > 0 {
            let start_pos = (sel_min - 1).min(max_start);
            for pos in (0..=start_pos).rev() {
                if hay_cmp[pos..pos + n_len] == needle_cmp[..] {
                    return Some(SearchMatch {
                        start_char: pos,
                        end_char: pos + n_len,
                    });
                }
            }
        }
        if wrap_around {
            for pos in (sel_min..=max_start).rev() {
                if hay_cmp[pos..pos + n_len] == needle_cmp[..] {
                    return Some(SearchMatch {
                        start_char: pos,
                        end_char: pos + n_len,
                    });
                }
            }
        }
    }

    None
}

/// Comprueba si un fragmento coincide con `query` según `match_case`.
pub fn equals_query(segment: &str, query: &str, match_case: bool) -> bool {
    if match_case {
        segment == query
    } else {
        segment.to_lowercase() == query.to_lowercase()
    }
}

/// Reemplaza todas las ocurrencias de `query` por `replacement`.
/// Devuelve `(nuevo_texto, cantidad_reemplazada)`.
pub fn replace_all(
    text: &str,
    query: &str,
    replacement: &str,
    match_case: bool,
) -> (String, usize) {
    if text.is_empty() || query.is_empty() {
        return (text.to_owned(), 0);
    }

    if match_case {
        let count = text.matches(query).count();
        if count == 0 {
            return (text.to_owned(), 0);
        }
        return (text.replace(query, replacement), count);
    }

    let hay_chars: Vec<char> = text.chars().collect();
    let needle_cmp: Vec<char> = query
        .chars()
        .map(|c| c.to_lowercase().next().unwrap_or(c))
        .collect();
    let hay_cmp: Vec<char> = hay_chars
        .iter()
        .map(|c| c.to_lowercase().next().unwrap_or(*c))
        .collect();

    let n_len = needle_cmp.len();
    if n_len > hay_chars.len() {
        return (text.to_owned(), 0);
    }

    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let mut count = 0;

    while i < hay_chars.len() {
        if i + n_len <= hay_chars.len() && hay_cmp[i..i + n_len] == needle_cmp[..] {
            out.push_str(replacement);
            i += n_len;
            count += 1;
        } else {
            out.push(hay_chars[i]);
            i += 1;
        }
    }

    (out, count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_and_col_math() {
        let s = "abc\ndef\nghi";
        assert_eq!(line_col_from_char_index(s, 0), (1, 1));
        assert_eq!(line_col_from_char_index(s, 3), (1, 4));
        assert_eq!(line_col_from_char_index(s, 4), (2, 1));
        assert_eq!(line_col_from_char_index(s, 9), (3, 2));
        assert_eq!(total_lines(s), 3);
        assert_eq!(char_index_of_line(s, 2), Some(4));
        assert_eq!(char_index_of_line(s, 4), None);
    }

    #[test]
    fn find_down_up_and_wrap() {
        let text = "Hola mundo, hola Rust, HOLA notepad";
        let m1 = find_next(text, "hola", 0, 0, false, true, true).unwrap();
        assert_eq!(
            m1,
            SearchMatch {
                start_char: 0,
                end_char: 4
            }
        );

        let m2 = find_next(text, "hola", m1.start_char, m1.end_char, false, true, true).unwrap();
        assert_eq!(
            m2,
            SearchMatch {
                start_char: 12,
                end_char: 16
            }
        );

        let m3 = find_next(text, "hola", m2.start_char, m2.end_char, false, true, true).unwrap();
        assert_eq!(
            m3,
            SearchMatch {
                start_char: 23,
                end_char: 27
            }
        );

        // Wrap around
        let m4 = find_next(text, "hola", m3.start_char, m3.end_char, false, true, true).unwrap();
        assert_eq!(m4, m1);

        // Up from m2 goes back to m1
        let up = find_next(text, "hola", m2.start_char, m2.end_char, false, true, false).unwrap();
        assert_eq!(up, m1);
    }

    #[test]
    fn replace_all_case_insensitive() {
        let (out, count) = replace_all("Uno UNO uno", "uno", "dos", false);
        assert_eq!(count, 3);
        assert_eq!(out, "dos dos dos");
    }
}
