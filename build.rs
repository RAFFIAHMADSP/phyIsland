fn main() {
    embed_resource::compile("app.rc", embed_resource::NONE)
        .manifest_required()
        .expect("manifest gagal disematkan");
    slint_build::compile("ui/island.slint").expect("UI Slint tidak valid");
}
