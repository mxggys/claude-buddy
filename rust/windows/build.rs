//! Programm-Symbol in die .exe packen (Startmenü, Apps, Explorer).
//! Unter Windows Pflicht; beim Prüfen von Linux aus ohne Resource-Compiler nur ein Hinweis.

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=app.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let result = embed_resource::compile("app.rc", embed_resource::NONE);
    if std::env::var("HOST").is_ok_and(|h| h.contains("windows")) {
        result.manifest_required().expect("Programm-Symbol");
    } else if let Err(e) = result.manifest_optional() {
        println!("cargo:warning=Programm-Symbol nicht eingebaut (kein Resource-Compiler): {e}");
    }
}
