# Retro Notepad (Rust Edition — Windows 10)

[![Rust 2021](https://img.shields.io/badge/Rust-Edition%202021-DEA584.svg?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Unsafe Code](https://img.shields.io/badge/unsafe__code-forbid-brightgreen.svg)](src/main.rs)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D6.svg)](https://www.microsoft.com/windows)
[![GUI](https://img.shields.io/badge/GUI-eframe%20%2F%20egui%200.29-4B8BBE.svg)](https://github.com/emilk/egui)
[![Version](https://img.shields.io/badge/Version-1.0.0-blue.svg)](Cargo.toml)
[![CI](https://github.com/DaniWalker1/RetroNotepadRust/actions/workflows/ci.yml/badge.svg)](https://github.com/DaniWalker1/RetroNotepadRust/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/DaniWalker1/RetroNotepadRust?label=Release)](https://github.com/DaniWalker1/RetroNotepadRust/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

> **¿Buscas la versión nativa Win32 ultra ligera (< 300 KB)?** Visita [RetroNotepad (C++20 / Win32)](https://github.com/DaniWalker1/RetroNotepad). Esta edición en **Rust** prioriza la seguridad de memoria (`#![forbid(unsafe_code)]`) y la arquitectura multiplataforma de interfaz con `eframe`/`egui`.

**Retro Notepad (Edición Rust)** es una réplica fiel del **Bloc de notas clásico de Windows 10**, escrita **100% en Rust seguro** con `#![forbid(unsafe_code)]` a nivel de crate (cero bloques o funciones `unsafe` en el código fuente del proyecto).

Ofrece la estética clásica, menús, atajos, codificaciones y comportamiento tradicional de Windows 10 en un ejecutable nativo compilado con optimizaciones LTO y *strip* de símbolos.

---

## Características

### Interfaz clásica de Windows 10
- **Tipografía real del sistema:** carga `Segoe UI` para menús, barra de estado y diálogos, y `Consolas` (11 pt por defecto) para el editor directamente desde `WINDIR\Fonts` (con respaldo a las fuentes integradas de `egui`).
- **Estilo visual fiel:** esquinas rectas, menú clásico (`#F2F2F2`), resaltado azul claro (`#91C9F7`), acento (`#0078D7`), botones estándar (`#E1E1E1`) y barras de desplazamiento planas de 14 px.
- **Menús completos y menú contextual:** barra superior con **Archivo**, **Edición**, **Formato**, **Ver** y **Ayuda**, más menú contextual con clic derecho en el editor.
- **Barra de estado de 4 paneles** (`Lín. X, Col. Y` | `Zoom %` | `Fin de línea` | `Codificación`):
  - Se puede mostrar u ocultar desde **Ver → Barra de estado**.
  - Clic izquierdo o clic derecho en el panel de codificación o de fin de línea permite cambiarlos directamente.
  - Doble clic en el panel de zoom restaura `100%`.
- **Protección de cambios sin guardar:** prefijo `*` en el título de la ventana y cuadro modal de confirmación (*Guardar*, *No guardar*, *Cancelar*) al crear un nuevo documento, abrir otro archivo, salir o cerrar la ventana (`X` / `Alt+F4`).
- **Icono embebido decodificado en Rust puro:** `app.ico` se incrusta en el binario y se decodifica mediante un parser propio (`src/icon.rs`) compatible con iconos BMP de 4 bits (paleta de 16 colores + máscara AND), 24 bits y 32 bits RGBA, con icono procedural de respaldo.

### Archivos, codificaciones y saltos de línea
- **Detección automática y preservación al guardar** de las codificaciones:
  - `UTF-8`
  - `UTF-8 con BOM`
  - `UTF-16 LE`
  - `UTF-16 BE`
  - `ANSI` (Windows-1252)
- **Detección automática y preservación** de fines de línea:
  - `Windows (CRLF)`
  - `Unix (LF)`
  - `Macintosh (CR)`
- **Diálogos nativos** de **Abrir** y **Guardar como** mediante `rfd` (añade `.txt` si no se indica extensión al guardar).
- **Arrastrar y soltar (*Drag & Drop*)** de archivos sobre la ventana y apertura pasando la ruta como argumento de línea de comandos.
- **Registro automático `.LOG`:** al abrir un archivo cuya primera línea es `.LOG`, inserta la fecha y hora actuales (`HH:MM DD/MM/AAAA`), mueve el cursor al final y desplaza la vista.
- **Nueva ventana (`Ctrl+Mayús+N`):** abre una nueva instancia independiente del ejecutable.
- **Configurar página e Impresión:**
  - Diálogo modal **Configurar página...** con selección de papel (*Carta*, *A4*, *Oficio (Legal)*, *Ejecutivo*), orientación (*Vertical* / *Horizontal*), márgenes en milímetros, encabezado, pie de página y vista previa en vivo.
  - **Imprimir... (`Ctrl+P`)** exporta el contenido a un archivo temporal `UTF-8 con BOM` (`CRLF`) y delega la impresión al sistema mediante PowerShell (`Start-Process -Verb Print`). *(La configuración de márgenes, encabezado y pie se conserva en la sesión actual dentro del diálogo, pero no se aplica todavía al trabajo enviado a la impresora.)*

### Edición, búsqueda y reemplazo
- **Deshacer (`Ctrl+Z`) y Rehacer (`Ctrl+Y`)** con pila de hasta 200 pasos y agrupación automática de ráfagas rápidas de escritura (ventana de 650 ms).
- **Edición básica y portapapeles nativo (`arboard`):** Cortar, Copiar, Pegar (normalizando saltos de línea internamente), Eliminar, Seleccionar todo e insertar **Hora y fecha (`F5`)**.
- **Búsqueda con Bing... (`Ctrl+E`):** abre la búsqueda del texto seleccionado en el navegador predeterminado con codificación URL UTF-8.
- **Buscar y Reemplazar flotantes (*modeless*):** motor basado en índices de caracteres Unicode (`src/search.rs`) con sensibilidad a mayúsculas/minúsculas, ajuste alrededor (*wrap around*) y dirección (*Arriba* / *Abajo*).
- **Ir a la línea (`Ctrl+G` / `Ctrl+T`):** diálogo modal que admite únicamente dígitos y valida el rango respecto al total de líneas.

### Formato y Vista
- **Ajuste de línea** dinámico con barras de desplazamiento adaptadas (`vertical` con ajuste activo, `ambas` con ajuste desactivado).
- **Diálogo Fuente...** con fuentes instaladas en `WINDIR\Fonts` (`Consolas`, `Courier New`, `Lucida Console`, `Segoe UI`, `Arial`, `Calibri`, `Cascadia Mono`, `Georgia`, `Tahoma`, `Times New Roman`, `Trebuchet MS`, `Verdana`, `Comic Sans MS`), estilos (*Normal*, *Cursiva*, *Negrita*, *Negrita cursiva*), tamaños clásicos de `8` a `72 pt` (o entrada manual de `6` a `120 pt`) y muestra en vivo `AaBbYyZz`.
- **Zoom** de `10%` a `500%` en pasos de `10%` mediante el menú **Ver → Zoom**, atajos de teclado o `Ctrl + Rueda del ratón`.

---

## Atajos de teclado

| Atajo | Acción |
| :--- | :--- |
| `Ctrl+N` | Nuevo documento |
| `Ctrl+Mayús+N` | Nueva ventana |
| `Ctrl+O` | Abrir archivo |
| `Ctrl+S` | Guardar |
| `Ctrl+Mayús+S` | Guardar como |
| `Ctrl+P` | Imprimir |
| `Ctrl+Z` | Deshacer |
| `Ctrl+Y` | Rehacer |
| `Ctrl+X` / `Ctrl+C` / `Ctrl+V` | Cortar / Copiar / Pegar |
| `Supr` | Eliminar selección |
| `Ctrl+A` | Seleccionar todo |
| `Ctrl+E` | Búsqueda con Bing (texto seleccionado) |
| `Ctrl+F` o `Ctrl+B` | Buscar |
| `F3` | Buscar siguiente |
| `Mayús+F3` | Buscar anterior |
| `Ctrl+H` o `Ctrl+R` | Reemplazar |
| `Ctrl+G` o `Ctrl+T` | Ir a la línea |
| `F5` | Insertar hora y fecha |
| `Ctrl++` / `Ctrl+=` | Acercar zoom (+10%) |
| `Ctrl+-` | Alejar zoom (−10%) |
| `Ctrl+0` | Restaurar zoom (100%) |
| `Ctrl + Rueda del ratón` | Acercar / alejar zoom |

---

## Estructura del proyecto

```text
RetroNotepadRust/
├── Cargo.toml       # Metadatos, dependencias y perfil de compilación release
├── Cargo.lock       # Versiones bloqueadas para compilaciones reproducibles
├── app.ico          # Icono clásico embebido en el ejecutable
├── README.md
└── src/
    ├── main.rs      # Punto de entrada, `#![forbid(unsafe_code)]` y ventana principal
    ├── app.rs       # Estado de NotepadApp, menús, barra de estado, editor y atajos
    ├── dialogs.rs   # Diálogos modales y flotantes (Guardar, Buscar, Fuente, Configurar página, Acerca de, Alertas)
    ├── encoding.rs  # Detección y serialización UTF-8/BOM, UTF-16 LE/BE, ANSI y CRLF/LF/CR
    ├── fonts.rs     # Carga de tipografías reales de Windows y catálogo para el diálogo Fuente
    ├── icon.rs      # Decodificador `.ico` en Rust puro (4/24/32 bpp) con respaldo procedural
    ├── search.rs    # Cálculo de Lín./Col., búsqueda bidireccional, wrap around y reemplazo masivo
    ├── theme.rs     # Paleta de colores, estilos y controles clásicos de Windows 10
    └── undo.rs      # Pila de Deshacer/Rehacer con agrupación de escritura
```

---

## Dependencias

| Crate | Versión | Uso |
| :--- | :--- | :--- |
| [`eframe`](https://crates.io/crates/eframe) | `0.29` | Framework GUI (`egui` + backend `glow`, `default_fonts`) |
| [`rfd`](https://crates.io/crates/rfd) | `0.15` | Diálogos nativos de Abrir y Guardar como |
| [`arboard`](https://crates.io/crates/arboard) | `3.4` | Acceso seguro al portapapeles del sistema |
| [`encoding_rs`](https://crates.io/crates/encoding_rs) | `0.8` | Decodificación y codificación ANSI (Windows-1252) |
| [`chrono`](https://crates.io/crates/chrono) | `0.4` | Marca de tiempo para `F5` y archivos `.LOG` |

---

## Compilación, ejecución y pruebas

### Requisitos
- **Rust** (edición 2021) y **Cargo** instalados (`rustup`).
- **Windows 10 / 11** recomendado (para fuentes de `WINDIR\Fonts`, impresión mediante `Start-Process -Verb Print` y apertura de enlaces mediante `cmd /C start`).

### Comandos

```powershell
# Ejecutar pruebas unitarias (encoding, search, undo, icon, app)
cargo test

# Compilar versión optimizada de producción
cargo build --release

# Ejecutar abriendo un archivo directamente
cargo run --release -- "C:\ruta\al\archivo.txt"
```

El perfil `release` está configurado con `opt-level = 3`, `lto = true`, `codegen-units = 1` y `strip = true`, y genera el ejecutable en:

```text
target\release\retro_notepad_rust.exe
```

En compilaciones `release` se activa `#![windows_subsystem = "windows"]` para iniciar sin ventana de consola.

---

## Pruebas unitarias incluidas

- **`src/encoding.rs`:** viaje de ida y vuelta para todas las codificaciones y fines de línea, además de detección de cabecera `.LOG`.
- **`src/search.rs`:** cálculo de línea/columna, total de líneas, salto por línea, búsqueda hacia abajo/arriba con *wrap around* y reemplazo masivo insensible a mayúsculas.
- **`src/undo.rs`:** operaciones de Deshacer y Rehacer.
- **`src/icon.rs`:** decodificación del icono `app.ico` embebido (32×32 RGBA).
- **`src/app.rs`:** codificación porcentual UTF-8 para búsquedas en Bing.

---

## Seguridad

- El crate declara **`#![forbid(unsafe_code)]`** en `src/main.rs`, garantizando en tiempo de compilación que no exista código `unsafe` dentro del código fuente del proyecto.
- Las operaciones de indexación de texto se realizan sobre índices de caracteres Unicode para evitar *panics* con acentos, emojis o caracteres multibyte.
- El archivo de configuración local `.cargo/config.toml` se excluye del repositorio mediante `.gitignore` para evitar rutas dependientes de la máquina.

---

## Descargas (Releases)

Los binarios compilados para Windows x64 (`.zip` portable con sumas `SHA256SUMS.txt`) se publican en la sección de [Releases](https://github.com/DaniWalker1/RetroNotepadRust/releases).

---

## Proyectos relacionados

- **[RetroNotepad (C++20 / Win32)](https://github.com/DaniWalker1/RetroNotepad):** implementación nativa 1:1 en C++20 y Win32 API pura (< 300 KB, hardening CFG/CET/ASLR/DEP, tema oscuro y soporte bilingüe).

---

## Licencia

Distribuido bajo la licencia **MIT**. Consulta el archivo [LICENSE](LICENSE) para más detalles.

Desarrollado por **DaniWalker1** (2026).
