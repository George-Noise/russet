//! `svgmin` — the release web build's favicon minifier, run by the trunk
//! `post_build` hook declared in `Trunk.toml`.
//!
//! Why this exists (owner request 2026-12-16): the release web page ships the
//! frozen icon SVG (`assets/made-without-ai/icon.svg`, the same source
//! `build.rs` rasterizes for the exe/window icons) byte-identical through
//! trunk's icon pipeline — 21.7 KB of Inkscape editor baggage (namedview,
//! grid/guide elements, editor attributes, a hidden layer, unreferenced
//! defs) that the browser only throws away. The release build should ship
//! the same LOOK in less bytes.
//!
//! What it does, in trunk's `post_build` stage (after trunk wrote the staged
//! `index.html`, before staging replaces `dist/`):
//!
//! 1. Exits 0 UNLESS `TRUNK_PROFILE` is `release` — dev builds (`trunk
//!    serve`, `trunk build`) and the dev favicon stay byte-identical; the
//!    minification is a release-only step by the owner's rule.
//! 2. Finds the staged favicon (`icon-<16-hex>.svg` — trunk's content-hash
//!    naming) in `TRUNK_STAGING_DIR`.
//! 3. MINIFIES it losslessly: parses the SVG with `usvg` 0.45 (the same
//!    library `build.rs` rides through resvg — one parser decides how "the
//!    icon parses" for every icon product) and writes the tree back with
//!    `Indent::None` and coordinate/transform precision 9 (the first
//!    precision that re-renders PIXEL-EXACT — measured over the frozen icon
//!    at 512/256/128/64/32/16 px; precision 8 already leaves ±1/255
//!    differences, lower precision drifts visibly). Parsing drops exactly
//!    what cannot reach the pixels: editor namespaces, metadata, comments,
//!    the `display:none` layer, unreferenced defs and ids; the write
//!    collapses the whitespace. Measured: 21740 → 10109 bytes (−53.5 %).
//! 4. RENAMES the file to `icon-<first-16-hex-of-its-own-sha384>.svg` (the
//!    content-addressed naming trunk's pipeline uses) and patches the staged
//!    `index.html`: the link's `href` and its `integrity` digest are
//!    recomputed for the minified bytes, so the page never carries a stale
//!    digest or a name/content mismatch.
//! 5. Prints one summary line. ANY inconsistency (no staged favicon is
//!    fine; a staged favicon without a matching link, more than one staged
//!    favicon, a link without an `integrity` attribute, an unparseable SVG)
//!    FAILS THE BUILD with a loud message — the helper never ships a page it
//!    could not fully verify.
//!
//! Dependency notes: `usvg` pins the same 0.45 line the root build.rs rides
//! (no new SVG implementation), `sha2` + `base64` recompute the integrity
//! digest — all build-time-only, no runtime code, no runtime libs. This
//! crate is a SELF-ROOTED workspace (see Cargo.toml): the main package's
//! manifests and locks never see it.
//!
//! Tests live in `src/tests.rs` (repo convention), including the
//! pixel-exactness proof against the frozen source; run from the repo root:
//! `cargo test --manifest-path scripts/svgmin/Cargo.toml`.

use std::fs;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use sha2::{Digest, Sha384};
use usvg::{Indent, Options, Tree, WriteOptions};

/// The staged favicon's name pattern: trunk's pipeline writes
/// `<original-stem>-<16-hex>.<ext>` — the icon lands as `icon-<hex>.svg`.
fn is_staged_icon_name(name: &str) -> bool {
    name.starts_with("icon-") && name.ends_with(".svg")
}

/// The write options for the minified output: one line, no attribute
/// wrapping, precision 9 — the first precision that re-renders the frozen
/// icon PIXEL-EXACT (see the module docs and the tests).
fn write_options() -> WriteOptions {
    WriteOptions {
        indent: Indent::None,
        attributes_indent: Indent::None,
        coordinates_precision: 9,
        transforms_precision: 9,
        ..WriteOptions::default()
    }
}

/// Parse `source` and write it back minified. Fails when the source does not
/// parse or when the written form does not re-parse (the written bytes are
/// what browsers will load — never ship a form this parser cannot read
/// back).
fn minify_svg(source: &str) -> Result<String, String> {
    let tree = Tree::from_str(source, &Options::default())
        .map_err(|err| format!("the icon SVG does not parse: {err}"))?;
    let minified = tree.to_string(&write_options());
    Tree::from_str(&minified, &Options::default())
        .map(|_| minified)
        .map_err(|err| format!("the minified icon SVG does not re-parse: {err}"))
}

/// The content-addressed file name for `bytes`: `icon-` + the first 16 hex
/// chars of the sha384 digest + `.svg` — the same 16-hex shape trunk's
/// content hash uses.
fn content_name(bytes: &[u8]) -> String {
    let hex: String = Sha384::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("icon-{}.svg", &hex[..16])
}

/// The `integrity` attribute value for `bytes`: `sha384-` + the standard
/// base64 of the digest — the format trunk's icon pipeline writes.
fn integrity_value(bytes: &[u8]) -> String {
    format!("sha384-{}", BASE64.encode(Sha384::digest(bytes)))
}

/// Replace the `integrity="..."` value inside `tag` with `digest`, keeping
/// the attribute and its quotes. The caller has already verified the tag
/// carries a `sha384-` integrity attribute.
fn with_integrity(tag: &str, digest: &str) -> String {
    let start = match tag.find("integrity=\"") {
        Some(offset) => offset + "integrity=\"".len(),
        None => return tag.to_string(),
    };
    let end = match tag[start..].find('"') {
        Some(len) => start + len,
        None => return tag.to_string(),
    };
    let mut patched = tag.to_string();
    patched.replace_range(start..end, digest);
    patched
}

/// Rewrite the single `rel="icon"` link in `html` — located by its EXACT
/// `href="/<old_name>"` (the page's comment block mentions the tag pattern
/// too, so a `rel="icon"` text search would hit the comment — the staged
/// favicon's real content-hash name is unique to the link) — to point at
/// `new_name` with `digest` as its integrity value. Every mismatch is an
/// ERROR (never a silent skip): no link naming the staged favicon, more than
/// one, a matched href outside a `rel="icon"` tag, or a link without an
/// `integrity` attribute all mean trunk's output changed shape and this page
/// must not ship unverified.
fn patch_icon_link(
    html: &str,
    old_name: &str,
    new_name: &str,
    digest: &str,
) -> Result<String, String> {
    let old_href = format!("href=\"/{old_name}\"");
    let count = html.matches(&old_href).count();
    if count == 0 {
        return Err(format!(
            "the staged index.html has no link to the staged favicon {old_name}"
        ));
    }
    if count > 1 {
        return Err(format!(
            "the staged index.html names {old_name} {count} times — expected exactly one link"
        ));
    }
    let href_pos = html.find(&old_href).expect("the href was just counted");
    let tag_start = html[..href_pos]
        .rfind('<')
        .ok_or_else(|| "the favicon link never opens with '<'".to_string())?;
    let tag_end = html[href_pos..]
        .find('>')
        .map(|offset| href_pos + offset)
        .ok_or_else(|| "the favicon link never closes with '>'".to_string())?;
    let tag = &html[tag_start..=tag_end];
    if !tag.contains("rel=\"icon\"") {
        return Err(format!(
            "the href naming {old_name} does not sit inside a rel=\"icon\" link"
        ));
    }
    if !tag.contains("integrity=\"sha384-") {
        return Err("the favicon link carries no sha384 integrity attribute".to_string());
    }
    let patched = with_integrity(
        &tag.replace(&old_href, &format!("href=\"/{new_name}\"")),
        digest,
    );
    Ok(html[..tag_start].to_string() + &patched + &html[tag_end + 1..])
}

/// Minify every staged icon and patch the staged page. `staging` is trunk's
/// `TRUNK_STAGING_DIR` at the `post_build` stage: the finished site, one
/// step before it replaces `dist/`.
fn minify_staging(staging: &Path) -> Result<(), String> {
    let mut icons: Vec<PathBuf> = fs::read_dir(staging)
        .map_err(|err| format!("the staging directory is not readable: {err}"))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .map(is_staged_icon_name)
                .unwrap_or(false)
        })
        .collect();
    icons.sort();
    if icons.is_empty() {
        // No staged favicon: the page no longer links one — nothing to do.
        return Ok(());
    }
    if icons.len() > 1 {
        return Err(format!(
            "{} staged favicons found — the page carries exactly one",
            icons.len()
        ));
    }

    let html_path = staging.join("index.html");
    let mut html = fs::read_to_string(&html_path)
        .map_err(|err| format!("the staged index.html is not readable: {err}"))?;

    let icon = &icons[0];
    let old_name = icon
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "the staged icon file name is not valid UTF-8".to_string())?
        .to_string();
    let source =
        fs::read_to_string(icon).map_err(|err| format!("{old_name} is not readable: {err}"))?;
    let original_len = source.len();
    let minified = minify_svg(&source)?;
    let new_name = content_name(minified.as_bytes());
    let digest = integrity_value(minified.as_bytes());

    let new_path = staging.join(&new_name);
    fs::write(&new_path, &minified)
        .map_err(|err| format!("{new_name} does not write into staging: {err}"))?;
    if new_name != old_name {
        fs::remove_file(icon).map_err(|err| format!("{old_name} does not leave staging: {err}"))?;
    }
    html = patch_icon_link(&html, &old_name, &new_name, &digest)?;
    fs::write(&html_path, &html)
        .map_err(|err| format!("the patched index.html does not write: {err}"))?;
    println!(
        "svgmin: {old_name} {original_len} -> {} bytes ({:.1}%), now {new_name}, integrity refreshed",
        minified.len(),
        100.0 * (minified.len() as f64) / (original_len as f64),
    );
    Ok(())
}

fn main() {
    let profile = std::env::var("TRUNK_PROFILE").unwrap_or_default();
    if profile != "release" {
        // Dev builds keep the byte-identical favicon: minification is a
        // release-only step (owner rule). Silent no-op — `trunk serve`
        // re-runs this hook on every rebuild.
        return;
    }
    let staging = match std::env::var("TRUNK_STAGING_DIR") {
        Ok(dir) => PathBuf::from(dir),
        Err(_) => {
            eprintln!(
                "svgmin: TRUNK_STAGING_DIR is not set — cannot locate trunk's staging directory"
            );
            std::process::exit(1);
        }
    };
    if let Err(err) = minify_staging(&staging) {
        eprintln!("svgmin: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests;
