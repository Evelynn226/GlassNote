fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=assets/formats.txt");
    println!("cargo:rerun-if-changed=assets/formats");
    println!("cargo:rerun-if-changed=assets/tabs");
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon("assets/app.ico")
        .set("FileDescription", "GlassNote")
        .set("ProductName", "GlassNote");
    for (i, ext) in include_str!("assets/formats.txt").lines().enumerate() {
        resource.set_icon_with_id(&format!("assets/formats/{ext}.ico"), &(101 + i).to_string());
    }
    let mut entries = String::from("match path {");
    for ext in include_str!("assets/formats.txt").lines() {
        entries.push_str(&format!(r#""formats/{ext}.png" => include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"),"/assets/formats/{ext}.png")).as_slice(),"#));
    }
    let mut icons = std::fs::read_dir("assets/tabs")
        .unwrap()
        .map(|file| file.unwrap().path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "png"))
        .collect::<Vec<_>>();
    icons.sort();
    let mut lookup = String::from("match ext {");
    for path in icons {
        let ext = path.file_stem().unwrap().to_str().unwrap();
        assert!(
            ext.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        );
        lookup.push_str(&format!(r#""{ext}" => "tabs/{ext}.png","#));
        entries.push_str(&format!(r#""tabs/{ext}.png" => include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"),"/assets/tabs/{ext}.png")).as_slice(),"#));
    }
    lookup.push_str(r#"_ => "tabs/txt.png"}"#);
    std::fs::write(
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("tab_icons.rs"),
        lookup,
    )
    .unwrap();
    entries.push_str("_=>return None}");
    std::fs::write(
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("icons.rs"),
        entries,
    )
    .unwrap();
    resource.compile().unwrap();
}
