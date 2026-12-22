//! Ausgabegeräte auflisten und die gesprochene WAV-Datei abspielen.

use cpal::traits::{DeviceTrait, HostTrait};
use std::io::Cursor;

pub fn list_output_devices() -> Vec<String> {
    let mut names = std::collections::BTreeSet::new();
    if let Ok(devices) = cpal::default_host().output_devices() {
        for name in devices.filter_map(|d| d.name().ok()) {
            if !name.trim().is_empty() {
                names.insert(name.trim().to_string());
            }
        }
    }
    names.into_iter().collect()
}

fn find_output_device(name: &str) -> Result<cpal::Device, String> {
    let host = cpal::default_host();
    let needle = name.trim();
    if needle.is_empty() {
        return host
            .default_output_device()
            .ok_or_else(|| "Kein Standard-Lautsprecher gefunden.".to_string());
    }
    let needle_lower = needle.to_lowercase();
    let mut partial: Option<cpal::Device> = None;
    let devs = host
        .output_devices()
        .map_err(|e| format!("Ausgabegeräte konnten nicht gelesen werden: {e}"))?;
    for dev in devs {
        if let Ok(dev_name) = dev.name() {
            if dev_name.eq_ignore_ascii_case(needle) {
                return Ok(dev);
            }
            if partial.is_none() && dev_name.to_lowercase().contains(&needle_lower) {
                partial = Some(dev);
            }
        }
    }
    partial.ok_or_else(|| format!("Kein passender Lautsprecher für '{needle}' gefunden."))
}

/// Spielt die Datei ab und kehrt erst danach zurück.
pub fn play(audio: Vec<u8>, output_device: &str, volume: f64) -> Result<(), String> {
    let device = find_output_device(output_device)?;
    let (_stream, handle) = rodio::OutputStream::try_from_device(&device)
        .map_err(|e| format!("Lautsprecher konnte nicht geöffnet werden: {e}"))?;
    let sink = rodio::Sink::try_new(&handle)
        .map_err(|e| format!("Audio-Ausgabekanal konnte nicht erstellt werden: {e}"))?;
    let decoder = rodio::Decoder::new(Cursor::new(audio))
        .map_err(|e| format!("Audio konnte nicht dekodiert werden: {e}"))?;
    sink.set_volume(volume.clamp(0.0, 1.0) as f32);
    sink.append(decoder);
    sink.sleep_until_end();
    Ok(())
}
