use prost::Message;

fn main() {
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
