use std::path::PathBuf;

fn main() {
  println!("cargo::rerun-if-changed=build.rs");

  let capnp_file = PathBuf::from("../capnproto/schema.capnp");

  println!("cargo::rerun-if-changed={}", capnp_file.display());
  ::capnpc::CompilerCommand::new()
    .src_prefix("../capnproto")
    .file(capnp_file)
    .run()
    .expect("Failed to compile capnproto schema");

  println!(
    "cargo::rustc-env={}={}",
    "DATABASE_URL",
    format!("sqlite:{}/{}", env!("CARGO_MANIFEST_DIR"), "sqlite.db")
  );
}
