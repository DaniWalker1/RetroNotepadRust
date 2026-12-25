//! Historial seguro de Deshacer / Rehacer para el editor de texto.

use std::time::{Duration, Instant};

const MAX_UNDO_STEPS: usize = 200;
const COALESCE_WINDOW: Duration = Duration::from_millis(650);

#[derive(Debug, Clone)]
pub struct UndoSnapshot {
    pub text: String,
    pub cursor_char: usize,
}

pub struct UndoStack {
    undo_stack: Vec<UndoSnapshot>,
    redo_stack: Vec<UndoSnapshot>,
    last_edit_time: Option<Instant>,
    last_edit_was_typing: bool,
}

impl Default for UndoStack {
    fn default() -> Self {
        Self::new()
    }
}

impl UndoStack {
    pub fn new() -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_edit_time: None,
            last_edit_was_typing: false,
        }
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.last_edit_time = None;
        self.last_edit_was_typing = false;
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    #[cfg(test)]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Registra un estado previo antes de una operación atómica (Pegar, Cortar, Reemplazar, etc.).
    pub fn push_atomic(&mut self, previous_text: String, cursor_char: usize) {
        self.push_internal(previous_text, cursor_char);
        self.last_edit_was_typing = false;
        self.last_edit_time = Some(Instant::now());
    }

    /// Registra un cambio proveniente de escritura interactiva agrupando ráfagas rápidas.
    pub fn push_typing(&mut self, previous_text: String, cursor_char: usize) {
        let now = Instant::now();
        let should_coalesce = self.last_edit_was_typing
            && self
                .last_edit_time
                .map(|t| now.duration_since(t) < COALESCE_WINDOW)
                .unwrap_or(false)
            && !self.undo_stack.is_empty();

        if !should_coalesce {
            self.push_internal(previous_text, cursor_char);
        } else {
            self.redo_stack.clear();
        }

        self.last_edit_was_typing = true;
        self.last_edit_time = Some(now);
    }

    fn push_internal(&mut self, text: String, cursor_char: usize) {
        if self.undo_stack.len() >= MAX_UNDO_STEPS {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(UndoSnapshot { text, cursor_char });
        self.redo_stack.clear();
    }

    pub fn undo(&mut self, current_text: String, current_cursor: usize) -> Option<UndoSnapshot> {
        let prev = self.undo_stack.pop()?;
        self.redo_stack.push(UndoSnapshot {
            text: current_text,
            cursor_char: current_cursor,
        });
        self.last_edit_was_typing = false;
        self.last_edit_time = None;
        Some(prev)
    }

    pub fn redo(&mut self, current_text: String, current_cursor: usize) -> Option<UndoSnapshot> {
        let next = self.redo_stack.pop()?;
        self.undo_stack.push(UndoSnapshot {
            text: current_text,
            cursor_char: current_cursor,
        });
        self.last_edit_was_typing = false;
        self.last_edit_time = None;
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_and_redo_work() {
        let mut stack = UndoStack::new();
        stack.push_atomic("".to_string(), 0);
        stack.push_atomic("Hola".to_string(), 4);

        assert!(stack.can_undo());
        let s1 = stack.undo("Hola mundo".to_string(), 10).unwrap();
        assert_eq!(s1.text, "Hola");
        assert!(stack.can_redo());

        let r1 = stack.redo(s1.text, s1.cursor_char).unwrap();
        assert_eq!(r1.text, "Hola mundo");
    }
}
