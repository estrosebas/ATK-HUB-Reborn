use atk_hal::{AsarReader, find_atk_main_asar, http_get_bytes};
use atk_protocol::MouseSkin;
use egui::{Color32, ColorImage, Context, Painter, Rect, TextureHandle, TextureOptions, pos2};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

#[derive(Debug, Clone, Copy)]
pub struct WallpaperPreset {
    pub id: &'static str,
    pub label_es: &'static str,
    pub host: &'static str,
    pub cdn_path: Option<&'static str>,
    pub cache_file: &'static str,
    /// Exact brightness multiplier (0..=255) matching ATK HUB's `currentEffects.brightness`.
    pub brightness: u8,
}

pub const WALLPAPER_PRESETS: &[WallpaperPreset] = &[
    WallpaperPreset {
        id: "leviatan_3",
        label_es: "Leviathan Azul (Dragón)",
        host: "wallpaper.atkgear.com",
        cdn_path: Some("/download/video/leviatan-3/wallpaper.webp"),
        cache_file: "leviatan-3.webp",
        brightness: 192, // 75% exact match to ATK HUB
    },
    WallpaperPreset {
        id: "default",
        label_es: "Oscuro predeterminado",
        host: "",
        cdn_path: None,
        cache_file: "",
        brightness: 255,
    },
    WallpaperPreset {
        id: "spring",
        label_es: "Primavera (Oscuro)",
        host: "bpcdn.atkgear.com",
        cdn_path: Some("/device/download/presets/assets/spring-bg.webp?v1"),
        cache_file: "spring-bg.webp",
        brightness: 220,
    },
    WallpaperPreset {
        id: "aspas",
        label_es: "Aspas",
        host: "bpcdn.atkgear.com",
        cdn_path: Some("/device/download/presets/assets/aspas-bg.webp?v1"),
        cache_file: "aspas-bg.webp",
        brightness: 205,
    },
    WallpaperPreset {
        id: "moon",
        label_es: "Luna",
        host: "bpcdn.atkgear.com",
        cdn_path: Some("/device/ossAssets/theme-background/moon.webp"),
        cache_file: "moon.webp",
        brightness: 225,
    },
    WallpaperPreset {
        id: "duckbill",
        label_es: "Duckbill",
        host: "bpcdn.atkgear.com",
        cdn_path: Some("/device/ossAssets/theme-background/duckbill.png"),
        cache_file: "duckbill.png",
        brightness: 150,
    },
    WallpaperPreset {
        id: "black-metals",
        label_es: "ATK Negro Dorado",
        host: "bpcdn.atkgear.com",
        cdn_path: Some("/device/ossAssets/theme-background/black-metals.png"),
        cache_file: "black-metals.png",
        brightness: 185,
    },
    WallpaperPreset {
        id: "liweitan",
        label_es: "Leviathan Claro",
        host: "bpcdn.atkgear.com",
        cdn_path: Some("/device/ossAssets/theme-background/liweitan-bg.jpg"),
        cache_file: "liweitan-bg.jpg",
        brightness: 130,
    },
    WallpaperPreset {
        id: "yinling",
        label_es: "Ala Plateada",
        host: "bpcdn.atkgear.com",
        cdn_path: Some("/device/ossAssets/theme-background/yinling.png"),
        cache_file: "yinling.png",
        brightness: 145,
    },
];

pub fn wallpaper_brightness(id: &str) -> u8 {
    WALLPAPER_PRESETS
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.brightness)
        .unwrap_or(192)
}

enum DecodedKind {
    Mouse(MouseSkin),
    Wallpaper(String),
}

struct DecodedAsset {
    kind: DecodedKind,
    image: ColorImage,
}

pub struct AssetCache {
    mouse_textures: HashMap<MouseSkin, TextureHandle>,
    mouse_requested: HashMap<MouseSkin, bool>,
    wallpaper_textures: HashMap<String, TextureHandle>,
    wallpaper_requested: HashMap<String, bool>,
    rx: Receiver<DecodedAsset>,
    tx: Sender<DecodedAsset>,
}

impl AssetCache {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            mouse_textures: HashMap::new(),
            mouse_requested: HashMap::new(),
            wallpaper_textures: HashMap::new(),
            wallpaper_requested: HashMap::new(),
            rx,
            tx,
        }
    }

    pub fn poll_uploads(&mut self, ctx: &Context) {
        while let Ok(decoded) = self.rx.try_recv() {
            match decoded.kind {
                DecodedKind::Mouse(skin) => {
                    let name = format!("atk_mouse_{:?}", skin);
                    let tex = ctx.load_texture(name, decoded.image, TextureOptions::LINEAR);
                    self.mouse_textures.insert(skin, tex);
                }
                DecodedKind::Wallpaper(key) => {
                    let name = format!("atk_wall_{key}");
                    let tex = ctx.load_texture(name, decoded.image, TextureOptions::LINEAR);
                    self.wallpaper_textures.insert(key, tex);
                }
            }
        }
    }

    pub fn get_or_load_mouse(&mut self, ctx: &Context, skin: MouseSkin) -> Option<&TextureHandle> {
        if !self.mouse_requested.contains_key(&skin) {
            self.mouse_requested.insert(skin, true);
            let tx = self.tx.clone();
            let ctx_clone = ctx.clone();
            thread::spawn(move || {
                if let Some(bytes) = load_mouse_webp_bytes(skin) {
                    if let Some(color_img) = decode_image(&bytes) {
                        let _ = tx.send(DecodedAsset {
                            kind: DecodedKind::Mouse(skin),
                            image: color_img,
                        });
                        ctx_clone.request_repaint();
                    }
                }
            });
        }
        self.mouse_textures.get(&skin)
    }

    pub fn get_or_load_wallpaper(
        &mut self,
        ctx: &Context,
        wallpaper_id: &str,
        custom_path: Option<&str>,
    ) -> Option<&TextureHandle> {
        if wallpaper_id == "default" {
            return None;
        }
        let cache_key = if wallpaper_id == "custom" {
            format!("custom:{}", custom_path.unwrap_or(""))
        } else {
            wallpaper_id.to_string()
        };

        if !self.wallpaper_requested.contains_key(&cache_key) {
            self.wallpaper_requested.insert(cache_key.clone(), true);
            let tx = self.tx.clone();
            let ctx_clone = ctx.clone();
            let id_owned = wallpaper_id.to_string();
            let custom_owned = custom_path.map(|s| s.to_string());
            let key_owned = cache_key.clone();

            thread::spawn(move || {
                let bytes = if id_owned == "custom" {
                    custom_owned.and_then(|p| std::fs::read(p).ok())
                } else {
                    load_preset_wallpaper_bytes(&id_owned)
                };
                if let Some(raw) = bytes {
                    if let Some(color_img) = decode_image(&raw) {
                        let _ = tx.send(DecodedAsset {
                            kind: DecodedKind::Wallpaper(key_owned),
                            image: color_img,
                        });
                        ctx_clone.request_repaint();
                    }
                }
            });
        }
        self.wallpaper_textures.get(&cache_key)
    }
}

/// Draw a full-bleed background wallpaper using CSS `object-fit: cover` math with brightness tint.
pub fn draw_cover_wallpaper(painter: &Painter, rect: Rect, tex: &TextureHandle, brightness: u8) {
    let img = tex.size_vec2();
    if img.x <= 0.0_f32
        || img.y <= 0.0_f32
        || rect.width() <= 0.0_f32
        || rect.height() <= 0.0_f32
    {
        return;
    }
    let img_aspect = img.x / img.y;
    let rect_aspect = rect.width() / rect.height();

    let (u0, v0, u1, v1) = if rect_aspect > img_aspect {
        let visible_v = img_aspect / rect_aspect;
        let pad = (1.0_f32 - visible_v) * 0.5_f32;
        (0.0_f32, pad, 1.0_f32, 1.0_f32 - pad)
    } else {
        let visible_u = rect_aspect / img_aspect;
        let pad = (1.0_f32 - visible_u) * 0.5_f32;
        (pad, 0.0_f32, 1.0_f32 - pad, 1.0_f32)
    };

    let uv = Rect::from_min_max(pos2(u0, v0), pos2(u1, v1));
    let tint = Color32::from_rgb(brightness, brightness, brightness);
    painter.image(tex.id(), rect, uv, tint);
}

fn decode_image(bytes: &[u8]) -> Option<ColorImage> {
    let dyn_img = image::load_from_memory(bytes).ok()?;
    let rgba = dyn_img.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

fn cache_base_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    base.join("ATK-HUB-Reborn")
}

fn load_preset_wallpaper_bytes(id: &str) -> Option<Vec<u8>> {
    let preset = WALLPAPER_PRESETS.iter().find(|p| p.id == id)?;
    let cdn = preset.cdn_path?;
    let dir = cache_base_dir().join("wallpapers");
    let cached = dir.join(preset.cache_file);

    if let Ok(bytes) = std::fs::read(&cached) {
        if bytes.len() > 2048 {
            return Some(bytes);
        }
    }

    if let Ok(bytes) = http_get_bytes(preset.host, cdn) {
        if bytes.len() > 2048 {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(&cached, &bytes);
            return Some(bytes);
        }
    }
    None
}

fn load_mouse_webp_bytes(skin: MouseSkin) -> Option<Vec<u8>> {
    let dir = cache_base_dir().join("assets");
    let fname = match skin {
        MouseSkin::White => "a9nearlink-white.webp",
        MouseSkin::Black => "a9-black.webp",
        MouseSkin::RoseRed => "a9nearlink-rose-red.webp",
    };
    let cached = dir.join(fname);

    if let Ok(bytes) = std::fs::read(&cached) {
        if bytes.len() > 1024 {
            return Some(bytes);
        }
    }

    if skin == MouseSkin::Black {
        if let Some(asar_path) = find_atk_main_asar() {
            if let Ok(reader) = AsarReader::open(asar_path) {
                if let Some(bytes) =
                    reader.read_mapped_mouse_asset("../assets/device/mouse/a9/black.webp")
                {
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = std::fs::write(&cached, &bytes);
                    return Some(bytes);
                }
            }
        }
    }

    let cdn = match skin {
        MouseSkin::White => "/device/ossAssets/a9nearlink/white.webp",
        MouseSkin::Black => "/device/ossAssets/a9/black.webp",
        MouseSkin::RoseRed => "/device/ossAssets/a9nearlink/rose-red.webp",
    };

    if let Ok(bytes) = http_get_bytes("bpcdn.atkgear.com", cdn) {
        if bytes.len() > 1024 {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(&cached, &bytes);
            return Some(bytes);
        }
    }

    None
}
