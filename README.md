<p align="center">
  <img src="docs/banner.jpg" alt="ATK HUB Reborn — 100% Native Rust" width="100%" />
</p>

<h1 align="center">ATK HUB Reborn</h1>

<p align="center">
  Controlador <strong>100% nativo en Rust (<code>egui</code> / <code>eframe</code>)</strong> para periféricos <strong>ATK / VXE / VGN</strong> en Windows — sin Electron, sin Chromium, sin WebView2 y en español completo.
</p>

<p align="center">
  <a href="https://github.com/estrosebas/ATK-HUB-Reborn/releases/latest"><img src="https://img.shields.io/github/v/release/estrosebas/ATK-HUB-Reborn?style=flat-square&color=F97316" alt="Release" /></a>
  <img src="https://img.shields.io/badge/Rust-100%25%20Nativo-F97316?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/RAM-~85%20MB-22C55E?style=flat-square" alt="RAM" />
  <img src="https://img.shields.io/badge/Licencia-MIT-64748B?style=flat-square" alt="MIT" />
</p>

---

## ¿Por qué ATK HUB Reborn?

| Característica | ATK HUB Oficial (Electron) | Experimento Tauri + WebView2 | **ATK HUB Reborn (Rust Nativo)** |
| :--- | :---: | :---: | :---: |
| **Motor de UI** | Chromium (Electron) | Edge WebView2 (6 procesos) | **OpenGL / `egui` nativo (1 proceso)** |
| **Consumo de RAM** | ~900 – 1,200 MB | ~824 MB | **~75 – 95 MB** |
| **Tamaño del binario** | ~280+ MB instalados | ~15 MB + WebView2 | **~3.4 MB (ejecutable único)** |
| **Procesos en segundo plano** | 6–9 procesos | 7 procesos | **1 proceso** |
| **Comunicación USB / HID** | WebHID + Node | Rust `hidapi` | **Rust `hidapi` doble handle (0 latencia)** |
| **Idioma** | Inglés / Chino | Parcheado | **Español nativo** |

---

## Comparación visual (Original vs ATK HUB Reborn)

| Vista | ATK HUB Original (Electron · ~1 GB RAM) | ATK HUB Reborn (Rust Nativo · ~85 MB RAM) |
| :--- | :---: | :---: |
| **Inicio** | ![Original Inicio](docs/screenshots/original-home.jpg) | ![Reborn Inicio](docs/screenshots/reborn-home.jpg) |
| **Ajustes de reasignación** | ![Original Reasignación](docs/screenshots/original-reassign.jpg) | ![Reborn Reasignación](docs/screenshots/reborn-reassign.jpg) |
| **Ajustes de parámetros** | ![Original Parámetros](docs/screenshots/original-params.jpg) | ![Reborn Parámetros](docs/screenshots/reborn-params.jpg) |

### Personalización integrada (Skins + Fondos de pantalla)

| Selector de color del ratón | Selector de fondos oficiales y locales |
| :---: | :---: |
| ![Skin Negro](docs/screenshots/reborn-home-black.jpg) | ![Selector de fondos](docs/screenshots/reborn-wallpapers.jpg) |

---

## Funcionalidades implementadas

- **Detección automática USB / 2.4G NearLink (BitMouse)** con reconexión en caliente (*hotplug*) y despertar rápido tras suspensión.
- **Telemetría real en vivo:** porcentaje de batería, estado de carga, versión de firmware del ratón y del receptor (`vX.Y.Z`), modelo exacto por `CID/MID`.
- **Perfiles integrados (`Perfil integrado1..4`)** almacenados en la memoria del ratón.
- **Ajustes de reasignación:** vista abierta sobre el render real del ratón con anillos punteados y tarjetas flotantes leyendo las asignaciones actuales del hardware.
- **Ajustes de rendimiento:** tasa de sondeo (`125` a `8000 Hz` según capacidad del receptor) y modo de rendimiento del sensor (**Modo básico**, **Firmware competitivo ATK**, **Alto rendimiento**).
- **Ajustes de DPI:** lectura y edición en vivo de todos los niveles DPI en EEPROM (`50 – 26,000 DPI`), ejes X/Y vinculados o independientes.
- **Ajustes de parámetros (layout 1:1):**
  - **Sincronización de movimiento (Motion Sync)**
  - **Corrección de línea recta (Angle Snapping)**
  - **Corrección de ondulación (Ripple Control)**
  - **Retraso antirrebote de botones (`0ms – 20ms`)**
  - **Tiempo de reposo (`30s – 30min`)**
  - **Altura LOD (`1mm / 2mm`)**
  - **Ajustes nativos de Windows (`Win32 SystemParametersInfoW`):** desplazamiento de rueda por líneas o por página, velocidad del puntero y aceleración.
- **Fondos de pantalla y personalización:**
  - Catálogo oficial de fondos de ATK HUB (incluyendo **Leviathan Azul**, Primavera, Aspas, Luna, Duckbill, ATK Negro Dorado, etc.) + opción de elegir cualquier imagen local (`.png`, `.jpg`, `.webp`).
  - Selector de color del ratón (**Blanco**, **Negro**, **Rojo rosa**) con descarga/caché local automática.
- **Bandeja del sistema (*System Tray*):**
  - Al pulsar `×` se oculta automáticamente en la bandeja del sistema (configurable en *Otros ajustes*).
  - Muestra la batería en tiempo real en el *tooltip* y se restaura con un clic izquierdo en el icono.

---

## Arquitectura del Workspace

```text
E:\ATK-HUB-Reborn-Rust\
├── Cargo.toml
└── crates\
    ├── atk-hal\        # Capa Windows: hidapi doble handle, HidP_GetCaps, Win32 SPI, WinHTTP, ASAR seek-only
    ├── atk-protocol\   # Drivers binarios puros (BitMouse / NearLink completo + catálogo VID/PID/CID/MID)
    ├── atk-core\       # Hilo worker asíncrono (hotplug, batería, cola de escritura sin bloquear UI, config.json)
    └── atk-ui\         # Interfaz nativa egui/eframe sin bordes, caché de texturas WebP/PNG/JPG y System Tray
```

---

## Hardware probado y compatible

- **ATK A9 Plus NK** (`VID=0x373B`, `PID=0x1216` receptor NANO 2.4G / `0x1224` cable USB, `CID=2, MID=4`) — **Verificado en hardware real (lectura y escritura)**.
- Familia **ATK NearLink / BitMouse** (`VID=0x373B`, `UP=0xFF05`).
- *(Próximamente)* Familia **CompX** (`VID=0x3554` — VXE R1, ATK X1, ATK F1, ATK Z1).

---

## Compilación desde código fuente

Requisitos: **Rust** (edition 2024) y **Visual Studio Build Tools (MSVC)** en Windows.

```powershell
# Ejecutar pruebas unitarias del protocolo
cargo test

# Compilar ejecutable final optimizado (LTO + strip)
cargo build --release
```

El ejecutable portable queda en:
`target\release\ATK-HUB-Reborn.exe`

> **Nota:** Para aplicar cambios al ratón sin conflictos HID, cierra el ATK HUB oficial antes de usar ATK HUB Reborn.

---

## Licencia

Distribuido bajo licencia **MIT**. Proyecto comunitario independiente, sin afiliación oficial con ATK Gear / VXE / VGN.
