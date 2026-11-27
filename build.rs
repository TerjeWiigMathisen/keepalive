fn main() {
    // Link Windows libraries
    println!("cargo:rustc-link-lib=user32");
    println!("cargo:rustc-link-lib=kernel32");

    // Specify Windows GUI subsystem
    println!("cargo:rustc-cdylib-link-arg=/SUBSYSTEM:WINDOWS");
    
    // Override entry point to WinMain
    println!("cargo:rustc-cdylib-link-arg=/ENTRY:WinMain");
}
