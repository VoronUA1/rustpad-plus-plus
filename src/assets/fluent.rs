use crate::foundation::Settings;
use anyhow::{Context, Result, ensure};
use std::{borrow::Cow, io::Cursor, sync::OnceLock};

pub const COLORS: &[&str] = &[
    "RADIO_DEFAULTCOLOR",
    "RADIO_RED",
    "RADIO_GREEN",
    "RADIO_BLUE",
    "RADIO_PURPLE",
    "RADIO_CYAN",
    "RADIO_OLIVE",
    "RADIO_YELLOW",
    "RADIO_ACCENTCOLOR",
    "RADIO_CUSTOMCOLOR",
];
pub const MODES: &[&str] = &["RADIO_PARTIAL", "RADIO_COMPLETE"];

fn source(key: &str) -> Option<&'static [u8]> {
    include!(concat!(env!("OUT_DIR"), "/fluent.rs"))
}

pub fn path(settings: &Settings, dark: bool, id: &str, disabled: bool, size: f32) -> (String, bool) {
    let theme = if dark { "dark" } else { "light" };
    if !settings.fluent() {
        return (format!("{theme}/{id}.png"), false);
    }
    let kind = if settings.enabled("RADIO_SMALLICON2") || settings.enabled("RADIO_BIGICON2") {
        "filled"
    } else {
        "regular"
    };
    let mut key = format!("{theme}/{kind}/{id}");
    if disabled {
        let alternative = format!("{key}-disabled");
        if source(&alternative).is_some() {
            key = alternative;
        }
    }
    let complete = settings.enabled("RADIO_COMPLETE");
    let mode = if complete { "complete" } else { "partial" };
    let color = match COLORS.iter().position(|key| settings.enabled(key)).unwrap_or_default() {
        1 => "e81123",
        2 => "008b00",
        3 => "0078d4",
        4 => "b146c2",
        5 => "00b7c3",
        6 => "498205",
        7 => "ffb900",
        8 => "accent",
        9 => &format!("{:06x}", settings.theme_colors.get("toolbar").copied().unwrap_or(0x0078d4)),
        _ if complete && dark => "dedede",
        _ if complete => "212121",
        _ => "default",
    };
    let disabled_image = key.ends_with("-disabled");
    let resolution = size.round().clamp(16., 96.) as u8;
    (format!("fluent/{key}/{resolution}/{mode}/{color}.png"), disabled_image)
}

fn frame(data: &'static [u8], size: u8) -> Option<&'static [u8]> {
    let count = u16::from_le_bytes(data.get(4..6)?.try_into().ok()?);
    let entry = data
        .get(6..6 + usize::from(count) * 16)?
        .as_chunks::<16>()
        .0
        .iter()
        .min_by_key(|e| (e[0].abs_diff(size), e[0] < size))?;
    let len = u32::from_le_bytes(entry[8..12].try_into().ok()?) as usize;
    let offset = u32::from_le_bytes(entry[12..16].try_into().ok()?) as usize;
    data.get(offset..offset.checked_add(len)?)
}

pub fn load(key: &str) -> Result<Option<Cow<'static, [u8]>>> {
    let Some((rest, color)) = key.strip_suffix(".png").and_then(|s| s.rsplit_once('/')) else { return Ok(None) };
    let Some((rest, mode)) = rest.rsplit_once('/') else { return Ok(None) };
    let Some((name, size)) = rest.rsplit_once('/') else { return Ok(None) };
    let Some(data) = source(name) else { return Ok(None) };
    let png = frame(data, size.parse()?).context("Missing toolbar resolution")?;
    if color == "default" || name.ends_with("-disabled") {
        return Ok(Some(Cow::Borrowed(png)));
    }
    let secondary = if name.starts_with("dark/") { 0x4cc2ff } else { 0x0078d4 };
    let replacement = if color == "accent" {
        static ACCENT: OnceLock<Option<u32>> = OnceLock::new();
        ACCENT.get_or_init(accent).unwrap_or(secondary)
    } else {
        u32::from_str_radix(color, 16)?
    };
    tint(png, (mode == "partial").then_some(secondary), replacement).map(|data| Some(Cow::Owned(data)))
}

fn tint(png: &[u8], from: Option<u32>, to: u32) -> Result<Vec<u8>> {
    let mut reader = png::Decoder::new(Cursor::new(png)).read_info()?;
    let mut pixels = vec![0; reader.output_buffer_size().context("Invalid icon dimensions")?];
    let info = reader.next_frame(&mut pixels)?;
    ensure!(
        info.color_type == png::ColorType::Rgba && info.bit_depth == png::BitDepth::Eight,
        "Unsupported toolbar image"
    );
    let target = to.to_be_bytes();
    for pixel in pixels.as_chunks_mut::<4>().0 {
        if pixel[3] > 0
            && from
                .is_none_or(|old| pixel[..3].iter().zip(&old.to_be_bytes()[1..]).all(|(a, b)| a.abs_diff(*b) <= 3))
        {
            pixel[..3].copy_from_slice(&target[1..]);
        }
    }
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, info.width, info.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        encoder.write_header()?.write_image_data(&pixels)?;
    }
    Ok(bytes)
}

#[cfg(windows)]
fn accent() -> Option<u32> {
    windows_registry::CURRENT_USER
        .open(r"Software\Microsoft\Windows\DWM")
        .ok()?
        .get_u32("ColorizationColor")
        .ok()
        .map(|value| value & 0xffffff)
}

#[cfg(target_os = "macos")]
fn accent() -> Option<u32> {
    let value =
        std::process::Command::new("/usr/bin/defaults").args(["read", "-g", "AppleAccentColor"]).output().ok()?;
    Some(match std::str::from_utf8(&value.stdout).ok()?.trim() {
        "-1" => 0x8e8e93,
        "0" => 0xff3b30,
        "1" => 0xff9500,
        "2" => 0xffcc00,
        "3" => 0x34c759,
        "5" => 0xaf52de,
        "6" => 0xff2d55,
        _ => 0x007aff,
    })
}

#[cfg(not(any(windows, target_os = "macos")))]
fn accent() -> Option<u32> {
    let value = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "accent-color"])
        .output()
        .ok()?;
    Some(match std::str::from_utf8(&value.stdout).ok()?.trim().trim_matches('\'') {
        "teal" => 0x2190a4,
        "green" => 0x3a944a,
        "yellow" => 0xc88800,
        "orange" => 0xed5b00,
        "red" => 0xe62d42,
        "pink" => 0xd56199,
        "purple" => 0x9141ac,
        "slate" => 0x6f8396,
        "blue" => 0x3584e4,
        _ => return None,
    })
}
