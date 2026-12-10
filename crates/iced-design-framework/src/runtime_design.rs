//! Runtime theme input is data only. No code, remote assets or filesystem references.
use iced::{Color, Font};
use serde::{Deserialize, Serialize};
use std::{io::Read, path::Path};

const MAX_BYTES: u64 = 128 * 1024;
const MAX_THEMES: usize = 32;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Typeface {
    #[default]
    System,
    ArchivoBlack,
    WorkSans,
    SpaceMono,
    Poppins,
    Nunito,
    PlusJakartaSans,
    DmSans,
    FiraCode,
    Monospace,
}
impl Typeface {
    pub fn font(self) -> Font {
        match self {
            Self::System => Font::DEFAULT,
            Self::Monospace => Font::MONOSPACE,
            Self::ArchivoBlack => Font::with_name("Archivo Black"),
            Self::WorkSans => Font::with_name("Work Sans"),
            Self::SpaceMono => Font::with_name("Space Mono"),
            Self::Poppins => Font::with_name("Poppins"),
            Self::Nunito => Font::with_name("Nunito"),
            Self::PlusJakartaSans => Font::with_name("Plus Jakarta Sans"),
            Self::DmSans => Font::with_name("DM Sans"),
            Self::FiraCode => Font::with_name("Fira Code"),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tokens {
    pub name: [u8; 32],
    pub background: u32,
    pub surface: u32,
    pub ink: u32,
    pub primary: u32,
    pub success: u32,
    pub danger: u32,
    pub border: u32,
    pub input: u32,
    pub button_ink: u32,
    pub card_radius: u16,
    pub button_radius: u16,
    pub input_radius: u16,
    pub border_width: u16,
    pub gap: u16,
    pub heading_size: u16,
    pub shadow: bool,
    pub headline_font: Typeface,
    pub body_font: Typeface,
    pub mono_font: Typeface,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Spec {
    schema_version: u16,
    name: String,
    background: String,
    surface: String,
    ink: String,
    primary: String,
    success: String,
    danger: String,
    border: String,
    input: String,
    button_ink: String,
    card_radius: u16,
    button_radius: u16,
    input_radius: u16,
    border_width: u16,
    gap: u16,
    heading_size: u16,
    shadow: bool,
    headline_font: Typeface,
    body_font: Typeface,
    mono_font: Typeface,
}
fn hex(s: &str) -> Result<u32, String> {
    if s.len() != 7 || !s.starts_with('#') || !s[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("Màu không hợp lệ: {s}; cần #RRGGBB"));
    }
    u32::from_str_radix(&s[1..], 16).map_err(|e| e.to_string())
}
pub fn rgb(v: u32) -> Color {
    Color::from_rgb8((v >> 16) as u8, (v >> 8) as u8, v as u8)
}
fn luminance(v: u32) -> f64 {
    let channel = |n: u32| {
        let x = n as f64 / 255.0;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel((v >> 16) & 255) + 0.7152 * channel((v >> 8) & 255) + 0.0722 * channel(v & 255)
}
fn contrast(a: u32, b: u32) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
pub fn readable_white(v: u32) -> bool {
    contrast(v, 0xffffff) >= contrast(v, 0)
}
impl Tokens {
    pub fn label(&self) -> &str {
        let end = self.name.iter().position(|b| *b == 0).unwrap_or(32);
        std::str::from_utf8(&self.name[..end]).unwrap_or("Invalid theme")
    }
    pub fn validate(self) -> Result<Self, String> {
        let name = self.label();
        if name.trim().is_empty()
            || name == "Invalid theme"
            || name.chars().any(char::is_control)
            || ["RawBlock", "ShopVibe", "Flip7", "Verdana Health"]
                .iter()
                .any(|n| n.eq_ignore_ascii_case(name))
        {
            return Err("Tên theme trống, không hợp lệ hoặc trùng preset".into());
        }
        if [
            self.background,
            self.surface,
            self.ink,
            self.primary,
            self.success,
            self.danger,
            self.border,
            self.input,
            self.button_ink,
        ]
        .iter()
        .any(|v| *v > 0xffffff)
        {
            return Err("Màu vượt RGB 24-bit".into());
        }
        if self.card_radius > 64
            || self.input_radius > 64
            || self.button_radius > 999
            || !(1..=5).contains(&self.border_width)
            || !(4..=48).contains(&self.gap)
            || !(24..=64).contains(&self.heading_size)
        {
            return Err("Design token ngoài giới hạn: card/input radius 0-64, button 0-999, border 1-5, gap 4-48, heading 24-64".into());
        }
        for (fg, bg) in [
            (self.ink, self.background),
            (self.ink, self.surface),
            (self.ink, self.input),
            (self.button_ink, self.primary),
        ] {
            if contrast(fg, bg) < 4.5 {
                return Err("Độ tương phản chữ/nền phải đạt tối thiểu 4.5:1".into());
            }
        }
        Ok(self)
    }
    fn from_spec(s: Spec) -> Result<Self, String> {
        if s.schema_version != 1 {
            return Err("Chỉ hỗ trợ schema_version = 1".into());
        }
        let n = s.name.trim().as_bytes();
        if n.is_empty() || n.len() > 32 || n.contains(&0) {
            return Err("Tên theme cần 1-32 byte UTF-8".into());
        }
        let mut name = [0; 32];
        name[..n.len()].copy_from_slice(n);
        Self {
            name,
            background: hex(&s.background)?,
            surface: hex(&s.surface)?,
            ink: hex(&s.ink)?,
            primary: hex(&s.primary)?,
            success: hex(&s.success)?,
            danger: hex(&s.danger)?,
            border: hex(&s.border)?,
            input: hex(&s.input)?,
            button_ink: hex(&s.button_ink)?,
            card_radius: s.card_radius,
            button_radius: s.button_radius,
            input_radius: s.input_radius,
            border_width: s.border_width,
            gap: s.gap,
            heading_size: s.heading_size,
            shadow: s.shadow,
            headline_font: s.headline_font,
            body_font: s.body_font,
            mono_font: s.mono_font,
        }
        .validate()
    }
    fn spec(self) -> Spec {
        let c = |v: u32| format!("#{v:06X}");
        Spec {
            schema_version: 1,
            name: self.label().into(),
            background: c(self.background),
            surface: c(self.surface),
            ink: c(self.ink),
            primary: c(self.primary),
            success: c(self.success),
            danger: c(self.danger),
            border: c(self.border),
            input: c(self.input),
            button_ink: c(self.button_ink),
            card_radius: self.card_radius,
            button_radius: self.button_radius,
            input_radius: self.input_radius,
            border_width: self.border_width,
            gap: self.gap,
            heading_size: self.heading_size,
            shadow: self.shadow,
            headline_font: self.headline_font,
            body_font: self.body_font,
            mono_font: self.mono_font,
        }
    }
    pub fn export(self, path: &Path) -> Result<(), String> {
        let s =
            serde_json::to_string_pretty(&self.validate()?.spec()).map_err(|e| e.to_string())?;
        std::fs::write(path, s).map_err(|e| e.to_string())
    }
}
fn read_limited(path: &Path) -> Result<String, String> {
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    f.take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("File theme vượt 128 KiB".into());
    }
    String::from_utf8(bytes).map_err(|e| e.to_string())
}
pub fn parse(s: &str, markdown: bool) -> Result<Tokens, String> {
    let mut block = String::new();
    let mut inside = false;
    let mut found = false;
    if markdown {
        for line in s.lines() {
            let t = line.trim();
            if !inside && (t == "```design-tokens" || t == "```json design-tokens") {
                if found {
                    return Err("Chỉ cho phép một khối design-tokens".into());
                }
                inside = true;
                found = true;
            } else if inside && t == "```" {
                inside = false;
            } else if inside {
                block.push_str(line);
                block.push('\n');
            }
        }
        if inside || !found {
            return Err("Markdown cần một khối fenced design-tokens JSON hợp lệ; xem designs/runtime-example.md. Không tự suy đoán token từ văn xuôi.".into());
        }
    }
    let spec = serde_json::from_str::<Spec>(if markdown { &block } else { s })
        .map_err(|e| format!("Schema theme: {e}"))?;
    Tokens::from_spec(spec)
}
pub fn import(path: &Path) -> Result<Tokens, String> {
    let ext = path
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext != "md" && ext != "json" {
        return Err("Chỉ hỗ trợ .json hoặc .md".into());
    }
    parse(&read_limited(path)?, ext == "md")
}
pub fn load_registry(root: &Path) -> Result<Vec<Tokens>, String> {
    let path = root.join("theme-registry.json");
    if !path.exists() {
        return Ok(vec![]);
    }
    let specs: Vec<Spec> =
        serde_json::from_str(&read_limited(&path)?).map_err(|e| e.to_string())?;
    if specs.len() > MAX_THEMES {
        return Err("Registry vượt 32 theme".into());
    }
    let mut out: Vec<Tokens> = Vec::new();
    for s in specs {
        let t = Tokens::from_spec(s)?;
        if out
            .iter()
            .any(|v| v.label().eq_ignore_ascii_case(t.label()))
        {
            return Err("Registry có tên trùng".into());
        }
        out.push(t);
    }
    Ok(out)
}
pub fn register(root: &Path, registry: &[Tokens], t: Tokens) -> Result<Vec<Tokens>, String> {
    let mut next = registry.to_vec();
    if t.label().eq_ignore_ascii_case("Translator Professional") {
        return Err("Theme tích hợp đã có sẵn; đổi name để import bản tùy chỉnh".into());
    }
    if next
        .iter()
        .any(|v| v.label().eq_ignore_ascii_case(t.label()))
    {
        return Err("Tên theme đã tồn tại; đổi name trong file rồi import lại".into());
    }
    if next.len() >= MAX_THEMES {
        return Err("Tối đa 32 theme tùy chỉnh".into());
    }
    next.push(t.validate()?);
    save_registry(root, &next)?;
    Ok(next)
}
pub fn save_registry(root: &Path, registry: &[Tokens]) -> Result<(), String> {
    if root.join("theme-registry.json").exists() {
        load_registry(root)?;
    }
    let specs: Vec<Spec> = registry.iter().map(|t| t.spec()).collect();
    let bytes = serde_json::to_vec_pretty(&specs).map_err(|e| e.to_string())?;
    let tmp = root.join("theme-registry.json.tmp");
    std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, root.join("theme-registry.json")).map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    const EX: &str = include_str!("../../../designs/runtime-example.json");
    #[test]
    fn valid() {
        assert!(parse(EX, false).is_ok());
        assert!(parse(&format!("# Theme\n```design-tokens\n{EX}\n```"), true).is_ok());
    }
    #[test]
    fn invalid() {
        assert!(parse(&EX.replace("#FFFFFF", "#GGGGGG"), false).is_err());
        assert!(parse(
            &EX.replace("\"schema_version\": 1", "\"schema_version\": 2"),
            false
        )
        .is_err());
        assert!(parse("# prose", true).is_err());
        assert!(parse(&format!("```design-tokens\n{EX}"), true).is_err());
    }
    #[test]
    fn contrast_gate() {
        let mut t = parse(EX, false).unwrap();
        t.ink = t.background;
        assert!(t.validate().is_err());
    }
    #[test]
    fn registry_roundtrip() {
        let root = std::env::temp_dir().join(format!(
            "book-theme-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let t = parse(EX, false).unwrap();
        let r = register(&root, &[], t).unwrap();
        assert_eq!(load_registry(&root).unwrap(), r);
        assert!(register(&root, &r, t).is_err());
        save_registry(&root, &[]).unwrap();
        assert!(load_registry(&root).unwrap().is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }
}
