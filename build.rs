//! Sets the runtime search path for the binaries and examples linking the EFL.
//!
//! A library crate cannot set a binary's runtime path; Cargo's `rustc-link-arg` applies only to the emitting package.

fn main() {
    println!("cargo:rerun-if-env-changed=PKG_CONFIG_PATH");
    println!("cargo:rerun-if-env-changed=ENKINDLE_PREFIX");

    let install = match std::env::var_os("ENKINDLE_PREFIX") {
        Some(prefix) => enkindle_build::discover_in(std::path::Path::new(&prefix)),
        None => enkindle_build::discover(),
    }
    .unwrap_or_else(|err| panic!("the EFL could not be located.\n\n{err}"));

    install.emit_cargo_directives();
    install.emit_rpath();
}
