// Pone el logo como icono del archivo .exe.
fn main() {
    println!("cargo:rerun-if-changed=assets/droidmic.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/droidmic.ico")
            .compile()
            .expect("No se pudo poner el icono al .exe");
    }
}
