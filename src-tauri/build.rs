use prost::Message;

fn main() {
    // Phonon nur einbauen, wenn das Modell lokal vorliegt (es liegt nicht im Repository).
    println!("cargo::rustc-check-cfg=cfg(phonon_bundled)");
    println!("cargo:rerun-if-changed=../phonon-modell");
    let files = ["config.json", "tokenizer.json", "default-voice.safetensors", "model.q8.gguf"];
    let model = std::path::Path::new("../phonon-modell");
    if files.iter().all(|f| model.join(f).is_file()) && model.join("voices").is_dir() {
        println!("cargo:rustc-cfg=phonon_bundled");
    }

    // Sonst bleibt nach einem neuen Logo das alte Symbol in der .exe.
    println!("cargo:rerun-if-changed=icons");

    println!("cargo:rerun-if-changed=proto/descriptor_set.bin");

    let bytes = std::fs::read("proto/descriptor_set.bin")
        .expect("Failed to read proto/descriptor_set.bin");
    let fds = prost_types::FileDescriptorSet::decode(bytes.as_slice())
        .expect("Failed to decode FileDescriptorSet");

    tonic_build::configure()
        .build_server(false)
        .compile_fds(fds)
        .expect("Failed to compile Star Citizen telemetry FileDescriptorSet");

    tauri_build::build();
}
