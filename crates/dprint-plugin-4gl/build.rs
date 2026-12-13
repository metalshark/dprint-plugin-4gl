use std::env;

fn main() {
  println!("cargo::rerun-if-changed=build.rs");
  // Removing relocation padding changes code offsets, so keep it for builds with debug info.
  if env::var("TARGET").as_deref() == Ok("wasm32-unknown-unknown") && env::var("DEBUG").as_deref() == Ok("false") {
    println!("cargo::rustc-link-arg-cdylib=--compress-relocations");
  }
}
