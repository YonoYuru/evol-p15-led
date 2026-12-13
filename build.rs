use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let out_path = Path::new(&out_dir);

    let manifest = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity
        type="win32"
        name="Microsoft.Windows.Common-Controls"
        version="6.0.0.0"
        processorArchitecture="*"
        publicKeyToken="6595b64144ccf1df"
        language="*"
      />
    </dependentAssembly>
  </dependency>
</assembly>"#;

    let manifest_path = out_path.join("app.manifest");
    fs::write(&manifest_path, manifest).unwrap();

    // Resource script (1 = CREATEPROCESS_MANIFEST_RESOURCE_ID, 24 = RT_MANIFEST)
    let rc_content = format!(
        "1 24 \"{}\"\n",
        manifest_path.display().to_string().replace('\\', "/")
    );
    let rc_path = out_path.join("app.rc");
    fs::write(&rc_path, rc_content).unwrap();

    let res_obj_path = out_path.join("app.res.o");

    // Compile resource dengan windres (bawaan MinGW/LLVM-MinGW)
    let status = Command::new("windres")
        .args([
            rc_path.to_str().unwrap(),
            "-O",
            "coff",
            "-o",
            res_obj_path.to_str().unwrap(),
        ])
        .status()
        .expect("Gagal menjalankan windres");

    assert!(status.success(), "windres gagal mengompilasi manifest");

    println!("cargo:rustc-link-arg={}", res_obj_path.display());
}