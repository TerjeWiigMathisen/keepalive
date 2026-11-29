fn main() {
    println!("cargo:rustc-link-lib=user32");
    println!("cargo:rustc-link-lib=kernel32");

    let subsystem_arg = if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        "/SUBSYSTEM:WINDOWS"
    } else {
        "-Wl,--subsystem,windows"
    };
    println!("cargo:rustc-link-arg-bin=keepalive={subsystem_arg}");
}
