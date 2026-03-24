fn main() {
    println!("cargo:rerun-if-changed=proto/hello.proto");

    tonic_build::configure()
        .build_client(true)
        .build_server(true)
        .compile(&["proto/hello.proto"], &["proto"])
        .expect("failed to compile protobuf definitions");
}


//fn main() -> Result<(), Box<dyn std::error::Error>> {
//    tonic_build::compile_protos("../proto/hello.proto")?;
//    OK(())
//}