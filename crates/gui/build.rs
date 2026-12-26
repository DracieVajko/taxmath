//! Ikona a informácie o verzii v súbore .exe, aby ho Windows ukázal ako plnohodnotnú aplikáciu.

fn main() {
    println!("cargo:rerun-if-changed=../../packaging/taxmath.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon("../../packaging/taxmath.ico")
        .set("ProductName", "TaxMath")
        .set("FileDescription", "TaxMath")
        .set("OriginalFilename", "taxmath.exe")
        .set("LegalCopyright", "MIT License");
    if let Err(error) = resource.compile() {
        // Bez Windows SDK sa dá program zostaviť, iba nebude mať ikonu.
        println!("cargo:warning=ikona sa do exe nepridala: {error}");
    }
}
