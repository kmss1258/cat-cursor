//! For Windows: the shaders, the icon and what the system wants to know about the program.
fn main() {
    println!("cargo:rerun-if-changed=assets"); let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    for n in ["cat", "flat"] { let from = format!("src/{n}.hlsl"); println!("cargo:rerun-if-changed={from}"); for kind in ["vs", "fs"] { std::fs::write(out.join(format!("{n}.{kind}")), compile(&std::fs::read(&from).unwrap(), kind)).unwrap(); } }
    #[cfg(windows)] winresource::WindowsResource::new().set_icon("assets/cat.ico").set_manifest_file("assets/app.manifest").set("ProductName", "Cat Cursor").set("FileDescription", "Cat Cursor").compile().unwrap();
}
#[cfg(windows)]
fn compile(src: &[u8], kind: &str) -> Vec<u8> {
    use windows::{Win32::Graphics::Direct3D::Fxc::*, core::s}; let (entry, target) = if kind == "vs" { (s!("vs"), s!("vs_4_0")) } else { (s!("fs"), s!("ps_4_0")) }; let (mut code, mut errors) = (None, None);
    unsafe { let r = D3DCompile(src.as_ptr() as _, src.len(), None, None, None, entry, target, D3DCOMPILE_OPTIMIZATION_LEVEL3, 0, &mut code, Some(&mut errors)); let b = code.or(errors).unwrap(); let b = std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()); assert!(r.is_ok(), "{}", String::from_utf8_lossy(b)); b.to_vec() }
}
/// Somewhere else only the code can be checked.
#[cfg(not(windows))]
fn compile(_: &[u8], _: &str) -> Vec<u8> { vec![] }
