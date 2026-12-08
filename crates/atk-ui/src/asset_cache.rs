use atk_hal::{AsarReader, find_atk_main_asar, http_get_bytes};
use atk_protocol::MouseSkin;
use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

struct DecodedAsset {
    skin: MouseSkin,
    image: ColorImage,
}

/// Asynchronous loader & GPU texture cache for real ATK mouse product renders (.webp).
/// Reads from local disk cache -> local ATK HUB `main/app.asar` -> official ATK CDN (cached once).
pub struct MouseTextureCache {
    textures: HashMap<MouseSkin, TextureHandle>,
    requested: HashMap<MouseSkin, bool>,
    rx: Receiver<DecodedAsset>,
    tx: Sender<DecodedAsset>,
}

impl MouseTextureCache {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            textures: HashMap::new(),
            requested: HashMap::new(),
            rx,
            tx,
        }
    }

    /// Poll any finished background decodes and upload them to GPU textures.
    pub fn poll_uploads(&mut self, ctx: &Context) {
        while let Ok(decoded) = self.rx.try_recv() {
            let name = format!("atk_mouse_{:?}", decoded.skin);
            let tex = ctx.load_texture(name, decoded.image, TextureOptions::LINEAR);
            self.textures.insert(decoded.skin, tex);
        }
    }

    /// Return the loaded texture for `skin`, or kick off a background load if not started yet.
    pub fn get_or_load(&mut self, ctx: &Context, skin: MouseSkin) -> Option<&TextureHandle> {
        if !self.requested.contains_key(&skin) {
            self.requested.insert(skin, true);
            let tx = self.tx.clone();
            let ctx_clone = ctx.clone();
            thread::spawn(move || {
                if let Some(bytes) = load_mouse_webp_bytes(skin) {
                    if let Ok(dyn_img) = image::load_from_memory(&bytes) {
                        let rgba = dyn_img.to_rgba8();
                        let size = [rgba.width() as usize, rgba.height() as usize];
                        let color_img = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                        let _ = tx.send(DecodedAsset {
                            skin,
                            image: color_img,
                        });
                        ctx_clone.request_repaint();
                    }
                }
            });
        }
        self.textures.get(&skin)
    }
}

fn cache_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    base.join("ATK-HUB-Reborn").join("assets")
}

fn cache_filename(skin: MouseSkin) -> &'static str {
    match skin {
        MouseSkin::White => "a9nearlink-white.webp",
        MouseSkin::Black => "a9-black.webp",
        MouseSkin::RoseRed => "a9nearlink-rose-red.webp",
    }
}

fn cdn_path(skin: MouseSkin) -> &'static str {
    match skin {
        MouseSkin::White => "/device/ossAssets/a9nearlink/white.webp",
        MouseSkin::Black => "/device/ossAssets/a9/black.webp",
        MouseSkin::RoseRed => "/device/ossAssets/a9nearlink/rose-red.webp",
    }
}

fn load_mouse_webp_bytes(skin: MouseSkin) -> Option<Vec<u8>> {
    let dir = cache_dir();
    let cached = dir.join(cache_filename(skin));

    // 1. Instant local disk cache hit
    if let Ok(bytes) = std::fs::read(&cached) {
        if bytes.len() > 1024 {
            return Some(bytes);
        }
    }

    // 2. Try local ATK HUB `resources/main/app.asar` (zero network!)
    if skin == MouseSkin::Black {
        if let Some(asar_path) = find_atk_main_asar() {
            if let Ok(reader) = AsarReader::open(asar_path) {
                if let Some(bytes) = reader.read_mapped_mouse_asset("../assets/device/mouse/a9/black.webp") {
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = std::fs::write(&cached, &bytes);
                    return Some(bytes);
                }
            }
        }
    }

    // 3. Fetch official asset once from ATK CDN (same URL ATK HUB uses) and cache on disk
    if let Ok(bytes) = http_get_bytes("bpcdn.atkgear.com", cdn_path(skin)) {
        if bytes.len() > 1024 {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(&cached, &bytes);
            return Some(bytes);
        }
    }

    None
}
