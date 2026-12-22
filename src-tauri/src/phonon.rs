//! Fest mitgelieferte deutsche Stimme: Phonon 40m German von Gradium (CC BY-NC 4.0,
//! nur nicht kommerziell). Sie steckt nur in der .exe, wenn beim Bauen der Ordner
//! `phonon-modell` vorhanden war.

use crate::alerts::VoiceDto;

pub const PREFIX: &str = "phonon:";

/// Deutsche Stimmen aus `gradium/phonon-voices`: (Kennung, Name).
const VOICES: [(&str, &str); 14] = [
    ("default", "Standard"),
    ("2A2fFf8SkDEJ8nzx", "Nele, weiblich"),
    ("4Mn9VfG2wsLLEzi5", "Jette, weiblich"),
    ("p6Uutkyi3j2iNAUu", "Annika, weiblich"),
    ("MxhgvuHuUER7qjmL", "Jule, weiblich"),
    ("MOrDPn052KUlnKXk", "Lotta, weiblich"),
    ("yadpmqsHVrYC0NJp", "Josefine, weiblich"),
    ("Adoh4wA9tp5QXJi9", "Svea, weiblich"),
    ("3ZKKapPOvuWFcw9f", "Anton, männlich"),
    ("Xn9xDzqSSr4xGTNg", "Mirko, männlich"),
    ("Kf5m22mROozoMWj3", "Mats, männlich"),
    ("yyS1KYWs6mXoEw7D", "Henrik, männlich"),
    ("20zdyYrQPzKlCwkk", "Leon, männlich"),
    ("R3uU1GTAZJotUhUs", "Mika, männlich"),
];

pub fn voices() -> Vec<VoiceDto> {
    if !cfg!(phonon_bundled) {
        return Vec::new();
    }
    VOICES
        .iter()
        .map(|(id, name)| VoiceDto {
            id: format!("{PREFIX}{id}"),
            name: format!("Phonon {name} (Gradium)"),
        })
        .collect()
}

#[cfg(not(phonon_bundled))]
pub fn synthesize(_: &str, _: &str) -> Result<Vec<u8>, String> {
    Err("Phonon ist in dieser Version nicht enthalten.".to_string())
}

#[cfg(phonon_bundled)]
pub use bundled::synthesize;

#[cfg(phonon_bundled)]
mod bundled {
    use ptts::checkpoint::{Checkpoint, ResolveOptions};
    use ptts::preprocess::Lang;
    use ptts::synth::{DeviceKind, Quant, SpeechOptions, Synth};
    use std::path::PathBuf;
    use std::sync::Mutex;

    macro_rules! model_file {
        ($name:literal) => {
            (
                $name,
                include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../phonon-modell/", $name))
                    .as_slice(),
            )
        };
    }

    const FILES: [(&str, &[u8]); 17] = [
        model_file!("voices/2A2fFf8SkDEJ8nzx.safetensors"),
        model_file!("voices/4Mn9VfG2wsLLEzi5.safetensors"),
        model_file!("voices/p6Uutkyi3j2iNAUu.safetensors"),
        model_file!("voices/MxhgvuHuUER7qjmL.safetensors"),
        model_file!("voices/MOrDPn052KUlnKXk.safetensors"),
        model_file!("voices/yadpmqsHVrYC0NJp.safetensors"),
        model_file!("voices/Adoh4wA9tp5QXJi9.safetensors"),
        model_file!("voices/3ZKKapPOvuWFcw9f.safetensors"),
        model_file!("voices/Xn9xDzqSSr4xGTNg.safetensors"),
        model_file!("voices/Kf5m22mROozoMWj3.safetensors"),
        model_file!("voices/yyS1KYWs6mXoEw7D.safetensors"),
        model_file!("voices/20zdyYrQPzKlCwkk.safetensors"),
        model_file!("voices/R3uU1GTAZJotUhUs.safetensors"),
        model_file!("config.json"),
        model_file!("tokenizer.json"),
        model_file!("default-voice.safetensors"),
        model_file!("model.q8.gguf"),
    ];

    /// Die Bibliothek liest aus Dateien, daher wird das Modell einmal ausgepackt.
    fn unpack() -> Result<PathBuf, String> {
        let dir = crate::config::config_file_path().with_file_name("phonon");
        let io = |e: std::io::Error| format!("Phonon konnte nicht ausgepackt werden: {e}");
        std::fs::create_dir_all(dir.join("voices")).map_err(io)?;
        for (name, bytes) in FILES {
            let path = dir.join(name);
            if std::fs::metadata(&path).is_ok_and(|m| m.len() == bytes.len() as u64) {
                continue;
            }
            std::fs::write(&path, bytes).map_err(io)?;
        }
        Ok(dir)
    }

    fn load() -> Result<Synth, String> {
        let err = |e: ptts::Error| format!("Phonon lädt nicht: {e}");
        let options = ResolveOptions {
            quant: Quant::Q80,
            weights: None,
        };
        let checkpoint = Checkpoint::resolve(unpack()?, options).map_err(err)?;
        let mut synth = checkpoint
            .builder(Lang::De)
            .device(DeviceKind::Cpu)
            .build()
            .map_err(err)?;
        checkpoint.register_voices(&mut synth);
        Ok(synth)
    }

    /// Liefert den gesprochenen Text als WAV-Datei im Speicher.
    pub fn synthesize(text: &str, voice: &str) -> Result<Vec<u8>, String> {
        // Das Modell bleibt nach der ersten Ansage geladen.
        static SYNTH: Mutex<Option<Synth>> = Mutex::new(None);
        let mut slot = SYNTH.lock().map_err(|_| "Phonon ist abgestürzt.".to_string())?;
        if slot.is_none() {
            *slot = Some(load()?);
        }
        let synth = slot.as_ref().ok_or("Phonon lädt nicht.")?;
        let pcm = synth
            .say_with(text, &SpeechOptions::default().voice(voice))
            .map_err(|e| format!("Phonon: {e}"))?;
        let mut wav = Vec::new();
        ptts::wav::write_pcm_as_wav(&mut wav, &pcm, synth.sample_rate(), 1)
            .map_err(|e| format!("Phonon: {e}"))?;
        Ok(wav)
    }

    #[cfg(test)]
    mod tests {
        /// Echte Ansage mit jeder Stimme, ohne Ton abzuspielen.
        #[test]
        #[ignore = "nur im Release-Modus schnell genug"]
        fn speaks_german_with_every_voice() {
            let mut outputs = std::collections::HashSet::new();
            for (id, name) in super::super::VOICES {
                let start = std::time::Instant::now();
                let wav = super::synthesize("Willkommen an Bord.", id).unwrap();
                println!("{name}: {} Bytes in {:?}", wav.len(), start.elapsed());
                assert!(wav.starts_with(b"RIFF") && wav.len() > 20_000, "{name}");
                outputs.insert(wav);
            }
            assert_eq!(outputs.len(), super::super::VOICES.len());
        }
    }
}
