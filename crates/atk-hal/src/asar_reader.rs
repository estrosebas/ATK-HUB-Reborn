use serde_json::Value;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy)]
struct EntryMeta {
    offset: u64,
    size: usize,
}

/// Zero-bloat seek-only ASAR reader: parses only the header index once (~50 KB RAM)
/// and reads individual assets on demand via `File::seek`.
pub struct AsarReader {
    path: PathBuf,
    data_offset: u64,
    entries: HashMap<String, EntryMeta>,
}

impl AsarReader {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref().to_path_buf();
        let mut f = File::open(&path).map_err(|e| format!("open asar: {e}"))?;

        let mut header_prefix = [0u8; 16];
        f.read_exact(&mut header_prefix)
            .map_err(|e| format!("read header prefix: {e}"))?;
        let header_size = u32::from_le_bytes([
            header_prefix[12],
            header_prefix[13],
            header_prefix[14],
            header_prefix[15],
        ]) as usize;

        if header_size == 0 || header_size > 16 * 1024 * 1024 {
            return Err(format!("invalid asar header size: {header_size}"));
        }

        let mut header_bytes = vec![0u8; header_size];
        f.read_exact(&mut header_bytes)
            .map_err(|e| format!("read header json: {e}"))?;
        let header: Value =
            serde_json::from_slice(&header_bytes).map_err(|e| format!("parse header json: {e}"))?;

        // Data starts after 16-byte prefix + 4-byte-aligned header JSON
        let aligned = (header_size + 3) & !3;
        let data_offset = 16u64 + aligned as u64;

        let mut entries = HashMap::new();
        walk_files(&header, "", &mut entries);

        Ok(Self {
            path,
            data_offset,
            entries,
        })
    }

    pub fn read_file(&self, virtual_path: &str) -> Option<Vec<u8>> {
        let key = virtual_path.trim_start_matches('/');
        let meta = self.entries.get(key)?;
        let mut f = File::open(&self.path).ok()?;
        f.seek(SeekFrom::Start(self.data_offset + meta.offset))
            .ok()?;
        let mut buf = vec![0u8; meta.size];
        f.read_exact(&mut buf).ok()?;
        Some(buf)
    }

    /// Find the first entry matching a prefix & suffix (useful for Vite hashed filenames).
    pub fn find_first(&self, prefix: &str, suffix: &str) -> Option<String> {
        self.entries
            .keys()
            .find(|k| k.starts_with(prefix) && k.ends_with(suffix))
            .cloned()
    }

    pub fn list_keys_matching(&self, needle: &str) -> Vec<String> {
        let lower = needle.to_ascii_lowercase();
        self.entries
            .keys()
            .filter(|k| k.to_ascii_lowercase().contains(&lower))
            .cloned()
            .collect()
    }

    /// Resolve a Vite-bundled mouse asset like `../assets/device/mouse/a9/black.webp`
    /// by inspecting `static/image-utils-*.js` inside `main/app.asar`.
    pub fn read_mapped_mouse_asset(&self, asset_path: &str) -> Option<Vec<u8>> {
        let utils_key = self.find_first("static/image-utils-", ".js")?;
        let js_bytes = self.read_file(&utils_key)?;
        let js = std::str::from_utf8(&js_bytes).ok()?;

        // Locate `"../assets/device/mouse/a9/black.webp":VAR`
        let needle = format!("\"{asset_path}\":");
        let idx = js.find(&needle)?;
        let after = &js[idx + needle.len()..];
        let var_name: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '$')
            .collect();
        if var_name.is_empty() {
            return None;
        }

        // Locate `VAR=new URL("filename.webp",import.meta.url).href`
        let url_needle = format!("{var_name}=new URL(\"");
        let u_idx = js.find(&url_needle)?;
        let u_after = &js[u_idx + url_needle.len()..];
        let end_quote = u_after.find('"')?;
        let hashed_file = &u_after[..end_quote];

        self.read_file(&format!("static/{hashed_file}"))
    }
}

fn walk_files(node: &Value, prefix: &str, out: &mut HashMap<String, EntryMeta>) {
    let Some(files) = node.get("files").and_then(|v| v.as_object()) else {
        return;
    };
    for (name, child) in files {
        let full = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        if child.get("files").is_some() {
            walk_files(child, &full, out);
        } else if let (Some(off_str), Some(size)) = (
            child.get("offset").and_then(|v| v.as_str()),
            child.get("size").and_then(|v| v.as_u64()),
        ) {
            if let Ok(offset) = off_str.parse::<u64>() {
                out.insert(
                    full,
                    EntryMeta {
                        offset,
                        size: size as usize,
                    },
                );
            }
        }
    }
}
