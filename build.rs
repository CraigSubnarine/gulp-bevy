// Builds the pictures into the game, so it loads in one go. A PNG dropped into my-art/ replaces the fish of
// the same name.
use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=my-art");
    println!("cargo:rerun-if-changed=assets");
    let root = env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = Path::new(&root);
    let pictures = |dir: &str, prefix: &str| {
        let mut list: Vec<_> = fs::read_dir(root.join(dir))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "png" || e == "webp"))
            .collect();
        list.sort();
        list.iter().map(|p| format!("    ({:?}, include_bytes!({p:?})),\n", format!("{prefix}{}", p.file_name().unwrap().to_string_lossy()))).collect::<String>()
    };
    let art: String = ["fish", "rocks", "spikes", "things", "back", "icons"].iter().map(|d| pictures(&format!("assets/{d}"), &format!("{d}/"))).collect();
    let list = format!(
        "pub const ART: &[(&str, &[u8])] = &[\n{art}];\npub const MY_ART: &[(&str, &[u8])] = &[\n{}];\n",
        pictures("my-art", "")
    );
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("art.rs"), list).unwrap();
}
