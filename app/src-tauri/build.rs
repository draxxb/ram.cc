fn main() {
    tauri_build::build();
    // The standalone GNU lib test harness needs Common Controls v6 as well.
    println!("cargo:rerun-if-env-changed=GLASS_TEST_RESOURCE");
    if let Ok(resource)=std::env::var("GLASS_TEST_RESOURCE") {
        println!("cargo:rustc-link-arg={resource}");
    }
}
