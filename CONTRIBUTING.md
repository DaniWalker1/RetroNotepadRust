# Guía de Contribución

¡Gracias por tu interés en contribuir a **Retro Notepad (Rust Edition)**!

## Cómo contribuir

1. Revisa los *issues* abiertos o abre uno nuevo antes de iniciar cambios grandes.
2. Haz un *fork* del repositorio y crea una rama descriptiva (`feat/...`, `fix/...`, `docs/...`).
3. Mantén el código libre de `unsafe` (`#![forbid(unsafe_code)]`).
4. Asegúrate de que las verificaciones pasen localmente antes de abrir un Pull Request:

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

5. Abre un Pull Request explicando claramente qué problema resuelve el cambio y cómo lo probaste.

## Convenciones

- Escribe mensajes de commit claros (recomendado estilo *Conventional Commits*, p. ej. `fix: ...`, `feat: ...`, `docs: ...`).
- Agrega pruebas unitarias para cualquier nueva lógica en `encoding`, `search`, `undo` o `icon`.
- Sigue el [Código de Conducta](CODE_OF_CONDUCT.md).
