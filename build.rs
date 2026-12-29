// Any PNG dropped into my-art/ is built into the game and replaces the art of the same name.
use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=my-art");
    let dir = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("my-art");
    let mut list = String::from("pub const MY_ART: &[(&str, &[u8])] = &[\n");
    for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "png") {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            list += &format!("    ({name:?}, include_bytes!({path:?})),\n");
        }
    }
    list += "];\n";
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("my_art.rs"), list).unwrap();
}
