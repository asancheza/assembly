use crate::Result;
use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    path::PathBuf,
};

fn versioned(name: &str, content: &[u8]) -> String {
    let mut hash = DefaultHasher::new();
    content.hash(&mut hash);
    format!("{name}?v={:016x}", hash.finish())
}

pub fn site(output: PathBuf) -> Result<()> {
    fs::create_dir_all(&output)?;
    let css = include_str!("../web/app.css");
    let js = include_str!("../web/app.js");
    let data = serde_json::to_vec_pretty(&crate::server::snapshot(false, true))?;
    let html = include_str!("../web/index.html")
        .replace(
            "data-catalog=\"api/catalog\"",
            &format!("data-catalog=\"{}\"", versioned("catalog.json", &data)),
        )
        .replace(
            "href=\"app.css\"",
            &format!("href=\"{}\"", versioned("app.css", css.as_bytes())),
        )
        .replace(
            "src=\"app.js\"",
            &format!("src=\"{}\"", versioned("app.js", js.as_bytes())),
        );
    fs::write(output.join("index.html"), html)?;
    fs::write(output.join("app.css"), css)?;
    fs::write(output.join("app.js"), js)?;
    fs::write(output.join("theme.css"), include_str!("../web/theme.css"))?;
    fs::write(output.join("theme.js"), include_str!("../web/theme.js"))?;
    fs::write(
        output.join("InterVariable.woff2"),
        include_bytes!("../web/InterVariable.woff2"),
    )?;
    fs::write(
        output.join("Inter-LICENSE.txt"),
        include_str!("../web/Inter-LICENSE.txt"),
    )?;
    fs::write(output.join("catalog.json"), data)?;
    println!(
        "Exported {} read-only lessons to {}. No shell, credentials or Resh assets included.",
        crate::catalog::LESSONS.len(),
        output.display()
    );
    Ok(())
}
