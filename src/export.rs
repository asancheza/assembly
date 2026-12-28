use crate::Result;
use std::{fs, path::PathBuf};

pub fn site(output: PathBuf) -> Result<()> {
    fs::create_dir_all(&output)?;
    let html = include_str!("../web/index.html").replace(
        "data-catalog=\"api/catalog\"",
        "data-catalog=\"catalog.json\"",
    );
    fs::write(output.join("index.html"), html)?;
    fs::write(output.join("app.css"), include_str!("../web/app.css"))?;
    fs::write(output.join("app.js"), include_str!("../web/app.js"))?;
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
    fs::write(
        output.join("catalog.json"),
        serde_json::to_vec_pretty(&crate::server::snapshot(false, true))?,
    )?;
    println!(
        "Exported {} read-only lessons to {}. No shell, credentials or Resh assets included.",
        crate::catalog::LESSONS.len(),
        output.display()
    );
    Ok(())
}
