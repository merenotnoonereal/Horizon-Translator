//! Rule `shadow-scalar-swizzle`. A shadow sampler's `texture()` returns a float, and GLSL lets a
//! scalar be swizzled (`texture(shadowtex0, p).x`); naga refuses it ("Can't lookup field on this
//! type"). The swizzle selects the value itself, so it is dropped.

use std::collections::BTreeSet;

use crate::files::Files;
use crate::fix::{Edits, sources};
use crate::glsl::{find_word, matching};
use crate::load::Eval;

const SHADOW_TYPES: &[&str] = &["sampler2DShadow", "samplerCubeShadow", "sampler2DArrayShadow"];
// `texelFetch` is left out: it is not defined for shadow samplers, naga treats it as a vec4
// fetch, and `.x` is then needed to get a float.
const SAMPLING: &[&str] = &["texture", "textureLod", "textureProj", "textureGrad"];

pub fn fix(files: &Files, _: &Eval) -> Edits {
    let srcs = sources(files);
    let mut shadow = BTreeSet::new();
    for (_, text) in &srcs {
        for ty in SHADOW_TYPES {
            for at in find_word(text, ty) {
                let rest = text[at + ty.len()..].trim_start();
                let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                if !name.is_empty() {
                    shadow.insert(name);
                }
            }
        }
    }
    if shadow.is_empty() {
        return Edits::new();
    }
    let mut edits = Edits::new();
    for (path, text) in srcs {
        if let Some((out, n)) = rewrite(&text, &shadow) {
            edits.insert(path, (out, format!("{n} swizzle(s)")));
        }
    }
    edits
}

/// The text with a single-component swizzle taken off every shadow-sampler result, and how many.
fn rewrite(text: &str, shadow: &BTreeSet<String>) -> Option<(String, usize)> {
    let mut hits: Vec<(usize, usize)> = Vec::new();
    for call in SAMPLING {
        for at in find_word(text, call) {
            let open = at + call.len();
            if text.as_bytes().get(open) != Some(&b'(') {
                continue;
            }
            let Some(close) = matching(text, open) else { continue };
            let inside = &text[open + 1..close];
            let first = inside.split(',').next().unwrap_or("").trim();
            if !shadow.contains(first) {
                continue;
            }
            let rest = &text[close + 1..];
            let ws = rest.len() - rest.trim_start().len();
            let after = &rest[ws..];
            if let Some(sw) = after.strip_prefix('.').and_then(|r| r.chars().next())
                && (sw == 'x' || sw == 'r')
                && !after[2..].starts_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.')
            {
                hits.push((close + 1 + ws, close + 3 + ws));
            }
        }
    }
    if hits.is_empty() {
        return None;
    }
    let mut out = text.to_owned();
    hits.sort();
    for (s, e) in hits.into_iter().rev() {
        out.replace_range(s..e, "");
    }
    let n = out.len().abs_diff(text.len()) / 2;
    Some((out, n))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shadow() -> BTreeSet<String> {
        BTreeSet::from(["shadowtex0HW".to_owned()])
    }

    #[test]
    fn a_shadow_texture_loses_its_scalar_swizzle() {
        let (out, n) = rewrite("float s = texture(shadowtex0HW, uv).x;", &shadow()).unwrap();
        assert_eq!(n, 1);
        assert_eq!(out, "float s = texture(shadowtex0HW, uv);");
        assert!(rewrite("float s = texture(shadowtex0HW, uv).xy;", &shadow()).is_none());
    }

    #[test]
    fn a_colour_texture_keeps_its_swizzle() {
        assert!(rewrite("float s = texture(colortex0, uv).x;", &shadow()).is_none());
    }

    #[test]
    fn a_texel_fetch_keeps_its_swizzle() {
        assert!(rewrite("float d = texelFetch(shadowtex0HW, ivec2(1), 0).x;", &shadow()).is_none());
    }
}
