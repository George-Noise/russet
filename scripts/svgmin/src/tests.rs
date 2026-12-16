//! Tests for the release favicon minifier. The frozen icon rides in via
//! `include_str!` (compile-time, no filesystem access at test time), and the
//! look-preservation test renders BOTH forms with resvg — the same renderer
//! `build.rs` uses for every icon product — proving the minified SVG the
//! release page ships rasterizes pixel-identical to the source.

use super::*;

/// The frozen vector source, exactly as the repo carries it.
const FROZEN: &str = include_str!("../../../assets/made-without-ai/icon.svg");

/// The favicon link's shape in trunk's staged output (the real hash/digest
/// from a measured build), INCLUDING the page comment that mentions the same
/// tag pattern — the patcher must touch only the real link.
const OLD_NAME: &str = "icon-58b2cb04204392a1.svg";
const PAGE: &str = r#"<!-- Favicon: trunk rewrites this tag to `<link rel="icon" href="/icon-<hash>.svg">` plus a sha384 integrity digest. -->
  <link rel="icon" href="/icon-58b2cb04204392a1.svg" integrity="sha384-UZS0BD5xUgUB5w9EVKc0EAACIWxdsZAudsDc83qCEnCSnUJIU1QC8mub3OvMiep6"/>
"#;

/// Render `svg` at `size`x`size` into a straight RGBA buffer, or panic —
/// the tests' inputs are compile-time constants and must always render.
fn render_rgba(svg: &str, size: u32) -> Vec<u8> {
    let tree = Tree::from_str(svg, &Options::default()).expect("the test SVG parses");
    let tree_size = tree.size();
    let side = size as f32;
    let transform = resvg::tiny_skia::Transform::from_scale(
        side / tree_size.width(),
        side / tree_size.height(),
    );
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size).expect("the pixmap allocates");
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    pixmap.data().to_vec()
}

#[test]
fn minified_frozen_icon_shrinks_and_stays_single_line() {
    let minified = minify_svg(FROZEN).expect("the frozen icon minifies");
    assert!(
        minified.len() < FROZEN.len(),
        "minification must shrink the file"
    );
    assert!(
        minified.starts_with("<svg "),
        "the written form starts with the svg element"
    );
    assert!(!minified.contains('\n'), "Indent::None writes one line");
}

#[test]
fn minified_frozen_icon_drops_the_editor_baggage() {
    let minified = minify_svg(FROZEN).expect("the frozen icon minifies");
    assert!(
        !minified.contains("sodipodi") && !minified.contains("inkscape:"),
        "editor namespaces never reach the shipped file"
    );
    assert!(
        !minified.contains("display=\"none\""),
        "the hidden layer is gone"
    );
    assert!(
        minified.contains("<linearGradient") && minified.contains("<mask"),
        "the real drawing (gradients, masks) stays"
    );
}

#[test]
fn minified_frozen_icon_renders_pixel_identical_at_every_size() {
    let minified = minify_svg(FROZEN).expect("the frozen icon minifies");
    for size in [512u32, 256, 128, 64, 32, 16] {
        let original = render_rgba(FROZEN, size);
        let shipped = render_rgba(&minified, size);
        assert!(
            original == shipped,
            "the {size} px render of the minified SVG is byte-identical"
        );
    }
}

#[test]
fn content_name_hashes_the_bytes_into_trunks_shape() {
    assert!(
        content_name(b"<svg/>") == "icon-5c31e3e1a3818ba8.svg",
        "the name is icon- plus the first 16 hex chars of the sha384 digest"
    );
    let other = content_name(b"");
    assert!(
        content_name(b"<svg/>") != other && other.starts_with("icon-"),
        "different bytes name different files, every name carries 16 hex chars"
    );
}

#[test]
fn integrity_value_is_sha384_over_the_exact_bytes() {
    assert!(
        integrity_value(b"")
            == "sha384-OLBgp1GsljhM2TJ+sbHjaiH9txEUvgdDTAzHv2P24donTt6/529l+9Ua0vFImLlb",
        "the empty digest matches the published sha384 test vector"
    );
    assert!(
        integrity_value(b"<svg/>")
            == "sha384-XDHj4aOBi6gW7Kz+KqI8rdLBm/IZpEIgkfgKVS17+MdfaWz0ItPBsmIuces8lbd3",
        "a non-empty digest matches the sha384-over-bytes test vector"
    );
}

#[test]
fn patch_rewrites_only_the_real_link() {
    let digest = integrity_value(b"<svg/>");
    let new_name = content_name(b"<svg/>");

    let patched = patch_icon_link(PAGE, OLD_NAME, &new_name, &digest).expect("the page patches");

    assert!(
        patched.contains(&format!("href=\"/{new_name}\" integrity=\"{digest}\"")),
        "the link points at the new content-addressed name with the fresh digest"
    );
    assert!(!patched.contains(OLD_NAME), "the old content hash is gone");
    assert!(
        patched.contains("<hash>.svg"),
        "the comment's example tag stays untouched"
    );
}

#[test]
fn patch_fails_loud_without_a_matching_link() {
    let digest = integrity_value(b"<svg/>");
    let result = patch_icon_link(
        PAGE,
        "icon-0000000000000000.svg",
        "icon-1111111111111111.svg",
        &digest,
    );
    assert!(
        result.is_err(),
        "no link naming the staged favicon is an error"
    );
}

#[test]
fn patch_fails_loud_without_the_integrity_attribute() {
    let page = format!("<link rel=\"icon\" href=\"/{OLD_NAME}\"/>\n");
    let result = patch_icon_link(&page, OLD_NAME, "icon-1111111111111111.svg", "sha384-x");
    assert!(result.is_err(), "a link without integrity is an error");
}

#[test]
fn patch_fails_loud_when_the_href_sits_outside_an_icon_link() {
    let page = format!("<a href=\"/{OLD_NAME}\">stub</a>\n");
    let result = patch_icon_link(&page, OLD_NAME, "icon-1111111111111111.svg", "sha384-x");
    assert!(
        result.is_err(),
        "a non-icon element carrying the href is an error"
    );
}

#[test]
fn staged_icon_name_matches_trunks_pipeline_only() {
    assert!(
        is_staged_icon_name("icon-58b2cb04204392a1.svg"),
        "trunk's content-hash name matches"
    );
    assert!(
        !is_staged_icon_name("icon.svg") && !is_staged_icon_name("favicon.svg"),
        "unhashed names never match"
    );
}
