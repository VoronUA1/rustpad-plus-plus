use std::{collections::BTreeMap, env, fs, io, path::PathBuf};

fn index_assets(name: &str) -> io::Result<()> {
    let input = format!("assets/{name}.json");
    println!("cargo:rerun-if-changed={input}");
    let records: BTreeMap<String, serde_json::Value> = serde_json::from_slice(&fs::read(input)?)?;
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("Missing OUT_DIR"))?);
    let mut index = String::from("std::sync::LazyLock::new(|| Library::new(vec![");
    for (i, (key, value)) in records.into_iter().enumerate() {
        let file = format!("{name}-{i}.json");
        fs::write(out.join(&file), serde_json::to_vec(&value)?)?;
        index.push_str(&format!("Entry::new({key:?},include_str!({file:?})),"));
    }
    index.push_str("]))");
    fs::write(out.join(format!("{name}.rs")), index)
}

fn fluent_icons() -> io::Result<()> {
    println!("cargo:rerun-if-changed=assets/fluent");
    let mut files = BTreeMap::new();
    for theme in ["light", "dark"] {
        for style in ["regular", "filled"] {
            for entry in fs::read_dir(format!("assets/fluent/{theme}/{style}"))? {
                let path = entry?.path();
                if path.extension().is_none_or(|ext| ext != "ico") {
                    continue;
                }
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .ok_or_else(|| io::Error::other("Invalid icon name"))?;
                let key = format!("{theme}/{style}/{stem}");
                files.insert(key.clone(), format!("/assets/fluent/{key}.ico"));
            }
        }
    }
    let mut index = String::from("match key {");
    for (name, path) in files {
        index
            .push_str(&format!("{name:?}=>Some(include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"),{path:?}))),"));
    }
    index.push_str("_=>None}");
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("Missing OUT_DIR"))?);
    fs::write(out.join("fluent.rs"), index)
}

fn main() -> io::Result<()> {
    fluent_icons()?;
    index_assets("themes")?;
    index_assets("lexers")?;
    index_assets("completion")?;
    println!("cargo:rerun-if-changed=build/icon.ico");

    #[cfg(target_os = "windows")]
    {
        let ico = std::path::Path::new("build/icon.ico");
        if ico.exists()
            && let Some(ico_str) = ico.to_str()
        {
            let mut res = winresource::WindowsResource::new();
            res.set_icon(ico_str);
            res.set("ProductName", "Rustpad++");
            res.set("FileDescription", "Rustpad++ Text Editor");
            if let Err(err) = res.compile() {
                println!("cargo:warning=Could not embed Windows icon resource: {err}");
            }
        }
    }
    Ok(())
}
