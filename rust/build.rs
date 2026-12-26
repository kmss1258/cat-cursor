/// The icon and what Windows wants to know about the program.
fn main() {
    println!("cargo:rerun-if-changed=assets");
    #[cfg(windows)] winresource::WindowsResource::new().set_icon("assets/cat.ico").set_manifest_file("assets/app.manifest").set("ProductName", "Cat Cursor").set("FileDescription", "Cat Cursor").compile().unwrap();
}
