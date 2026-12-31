use std::{env, fmt::Write, fs, path::PathBuf};
fn main() {
    // Embed artwork beside the code so an installed game never depends on cwd.
    println!("cargo:rerun-if-changed=assets/lab");
    let mut entries = Vec::new();
    let root = PathBuf::from("assets/lab");
    let mut embed = |folder: &str, suffix: &str| {
        for file in fs::read_dir(root.join(folder)).unwrap() {
            let file = file.unwrap();
            let path = file.path();
            let Some(name) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            if !name.starts_with('.')
                && path.extension().is_some_and(|ext| ext == "qoi")
                && file.file_type().unwrap().is_file()
            {
                entries.push((
                    format!("{name}{suffix}"),
                    format!("/assets/lab/{folder}{name}.qoi"),
                ));
            }
        }
    };
    embed("", "");
    for size in [188, 235, 297] {
        embed(&format!("desks/{size}/"), &format!("@{size}"));
    }
    // The sprite cache binary-searches the raw keys. Escape both literals
    // only when writing Rust source, after sorting.
    entries.sort_unstable();
    let mut source = String::from("&[");
    for (key, path) in entries {
        writeln!(
            source,
            "({key:?},include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"),{path:?})) as &[u8]),"
        )
        .unwrap();
    }
    source.push(']');
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("sprites.rs"),
        source,
    )
    .unwrap();

    println!("cargo:rerun-if-env-changed=SDL2_LIB_DIR");
    println!("cargo:rerun-if-env-changed=FRONTIER_WINDOWS_RESOURCE");
    if let Ok(path) = env::var("FRONTIER_WINDOWS_RESOURCE")
        && env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
    {
        println!("cargo:rerun-if-changed={path}");
        println!("cargo:rustc-link-arg-bin=frontier-lab={path}");
    }
    if let Ok(dir) = std::env::var("SDL2_LIB_DIR") {
        println!("cargo:rustc-link-search=native={dir}")
    }
    match std::env::var("CARGO_CFG_TARGET_OS").unwrap().as_str() {
        "macos" => println!("cargo:rustc-link-arg=-Wl,-rpath,@executable_path/../Frameworks"),
        "linux" => println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN"),
        _ => (),
    }
}
