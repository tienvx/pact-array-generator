fn main() {
    // Regenerate protobufs
    tonic_build::compile_protos("proto/plugin.proto")
        .expect("Failed to compile protos");
}
