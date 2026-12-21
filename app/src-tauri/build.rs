fn main() {
    tauri_build::build();
    println!("cargo:rerun-if-changed=../../assist");
    let win = std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap());
    let dest =
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("ramcc.Assist.exe");
    let mut csc =
        std::process::Command::new(win.join("Microsoft.NET/Framework64/v4.0.30319/csc.exe"));
    csc.args(["/nologo","/codepage:65001","/optimize+","/platform:x64","/r:System.Drawing.dll,System.Windows.Forms.dll,System.Web.Extensions.dll,System.Runtime.dll,System.Runtime.InteropServices.WindowsRuntime.dll"])
       .arg(format!("/out:{}",dest.display()));
    for ns in [
        "Foundation",
        "Graphics",
        "Media",
        "Globalization",
        "Storage",
    ] {
        csc.arg(format!(
            r"/r:{}\System32\WinMetadata\Windows.{ns}.winmd",
            win.display()
        ));
    }
    for file in [
        "Scanner",
        "Tabs",
        "Worker",
        "Automation",
        "DayScreen",
        "GachaScreen",
        "GachaRun",
        "Sound",
        "Alerts",
        "Meter",
        "ManaLayout",
        "Cooldown",
    ] {
        csc.arg(
            std::env::current_dir()
                .unwrap()
                .join(format!(r"..\..\assist\{file}.cs")),
        );
    }
    let result = csc.output().expect("Windows .NET Framework compiler");
    assert!(
        result.status.success(),
        "{} {}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    // The standalone GNU lib test harness needs Common Controls v6 as well.
    println!("cargo:rerun-if-env-changed=GLASS_TEST_RESOURCE");
    if let Ok(resource) = std::env::var("GLASS_TEST_RESOURCE") {
        println!("cargo:rustc-link-arg={resource}");
    }
}
