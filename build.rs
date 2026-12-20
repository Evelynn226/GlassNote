fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=assets/formats.txt");
    println!("cargo:rerun-if-changed=assets/formats");
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon("assets/app.ico")
        .set("FileDescription", "GlassNote")
        .set("ProductName", "GlassNote");
    for (i, ext) in include_str!("assets/formats.txt").lines().enumerate() {
        resource.set_icon_with_id(&format!("assets/formats/{ext}.ico"), &(101 + i).to_string());
    }
    resource.compile().unwrap();
}
