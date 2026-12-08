# ATK HUB Reborn (Native Rust)

Controlador 100% nativo en **Rust + `egui`** para periféricos ATK / VXE / VGN — sin Electron, sin WebView2, sin Chromium y con un consumo de memoria ~25–35 MB de RAM.

## Arquitectura (Cargo Workspace)

- `crates/atk-hal` — Capa de hardware Windows: `hidapi` con doble handle (`read`/`write` sin contención), `HidP_GetCaps`, utilidades Win32 (`SystemParametersInfoW`) y lector ASAR *seek-only* opcional.
- `crates/atk-protocol` — Drivers binarios puros por protocolo (BitMouse / Nearlink completo, catálogo VID/PID/CID/MID y base extensible para CompX).
- `crates/atk-core` — Hilo de fondo dedicado para hotplug USB, telemetría de batería, cola de comandos no bloqueante y persistencia local (`%LOCALAPPDATA%\ATK-HUB-Reborn\config.json`).
- `crates/atk-ui` — Interfaz nativa `eframe`/`egui` inspirada en ATK HUB en español, con icono en la bandeja del sistema (`tray-icon`).

## Compilación

```powershell
cargo build --release
```

El ejecutable queda en `target/release/ATK-HUB-Reborn.exe`.

## Pruebas

```powershell
cargo test
```
