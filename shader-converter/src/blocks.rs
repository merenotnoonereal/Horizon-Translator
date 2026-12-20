//! Rule `block-varyings`. naga's GLSL reader refuses an interpolation qualifier on
//! an interface block member (`out DATA { flat vec2 offset; };`): "Expected Void,
//! Struct or a type, found Interpolation(Flat)". Iris and OptiFine accept it. A block
//! only groups varyings, so each member becomes a plain global varying with the same
//! qualifier and direction, and an instance name is dropped from its references.

use crate::files::Files;
use crate::fix::{Edits, sources};
use crate::load::Eval;

const QUALS: &[&str] = &["flat", "smooth", "noperspective", "centroid", "invariant"];

pub fn flatten(files: &Files, _: &Eval) -> Edits {
    let mut edits = Edits::new();
    for (path, text) in sources(files) {
        if let Some((out, n)) = flatten_text(&path, &text) {
            edits.insert(path, (out, format!("{n} block(s)")));
        }
    }
    edits
}

/// The file with every qualified interface block spread into plain varyings, and how many.
fn flatten_text(path: &str, text: &str) -> Option<(String, usize)> {
    let mut out = String::with_capacity(text.len());
    let mut lines = text.split_inclusive('\n').peekable();
    let mut instances: Vec<String> = Vec::new();
    let mut n = 0;
    while let Some(line) = lines.next() {
        let Some((dir, _)) = block_start(line, path) else {
            out.push_str(line);
            continue;
        };
        let mut body: Vec<&str> = Vec::new();
        let mut close = None;
        for l in lines.by_ref() {
            if l.trim_start().starts_with('}') {
                close = Some(l);
                break;
            }
            body.push(l);
        }
        let Some(close) = close else {
            // Not a block after all: put back what was read.
            out.push_str(line);
            for l in &body {
                out.push_str(l);
            }
            continue;
        };
        let members: Option<Vec<String>> = body
            .iter()
            .map(|l| {
                let t = l.trim();
                if t.is_empty() || t.starts_with("//") || t.starts_with('#') {
                    Some((*l).to_owned())
                } else {
                    member(l, dir)
                }
            })
            .collect();
        let qualified = body.iter().any(|l| has_qual(l));
        let Some(members) = members.filter(|_| qualified) else {
            out.push_str(line);
            for l in &body {
                out.push_str(l);
            }
            out.push_str(close);
            continue;
        };
        for m in members {
            out.push_str(&m);
        }
        let instance = close.trim_start_matches(|c: char| c.is_whitespace() || c == '}').trim_end_matches(|c: char| c.is_whitespace() || c == ';').trim();
        if !instance.is_empty() && instance.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            instances.push(instance.to_owned());
        }
        n += 1;
    }
    if n == 0 {
        return None;
    }
    for instance in instances {
        out = out.replace(&format!("{instance}."), "");
    }
    Some((out, n))
}

/// The direction of an interface block starting on this line, and its name.
fn block_start<'a>(line: &'a str, path: &str) -> Option<(&'static str, String)> {
    let t = line.split("//").next().unwrap_or(line).trim();
    let open = t.find('{')?;
    if !t[open + 1..].trim().is_empty() {
        return None; // members on the opening line: not handled
    }
    let words: Vec<&str> = t[..open].split_whitespace().collect();
    let at = words.iter().position(|w| ["in", "out", "varying"].contains(w))?;
    if !words[..at].iter().all(|w| QUALS.contains(w)) || words.len() != at + 2 {
        return None;
    }
    let name = words[at + 1];
    if !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return None;
    }
    let dir = match words[at] {
        "varying" if path.ends_with(".fsh") => "in",
        "varying" => "out",
        "in" => "in",
        _ => "out",
    };
    Some((dir, name.to_owned()))
}

fn has_qual(line: &str) -> bool {
    let t = line.trim_start();
    QUALS.iter().any(|q| t.strip_prefix(q).is_some_and(|r| r.starts_with(|c: char| c.is_whitespace())))
}

/// One member declaration as a global varying, or None when the line is not one.
fn member(line: &str, dir: &str) -> Option<String> {
    let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();
    let (code, comment) = match line.find("//") {
        Some(i) => (&line[..i], &line[i..]),
        None => (line, ""),
    };
    let semi = code.rfind(';')?;
    if !code[semi + 1..].trim().is_empty() {
        return None;
    }
    let mut rest = code[..semi].trim();
    if rest.is_empty() {
        return None;
    }
    let mut quals = String::new();
    loop {
        let Some((q, r)) = QUALS.iter().find_map(|q| {
            rest.strip_prefix(q).filter(|r| r.starts_with(|c: char| c.is_whitespace())).map(|r| (*q, r.trim_start()))
        }) else {
            break;
        };
        quals.push_str(q);
        quals.push(' ');
        rest = r;
    }
    let mut it = rest.splitn(2, char::is_whitespace);
    let ty = it.next()?;
    let names = it.next()?.trim();
    if names.is_empty() {
        return None;
    }
    let comment = if comment.is_empty() { String::new() } else { format!(" {comment}") };
    Some(format!("{indent}{quals}{dir} {ty} {names};{comment}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flat_block_member_becomes_a_plain_varying() {
        let vsh = "#version 130\nout DATA {\n\tflat vec2 offset;\n#ifdef X\n\tflat vec3 sun;\n#endif\n};\nvoid main() {}\n";
        let (out, n) = flatten_text("a.vsh", vsh).unwrap();
        assert_eq!(n, 1);
        assert!(out.contains("\tflat out vec2 offset;\n#ifdef X\n\tflat out vec3 sun;\n#endif\n"), "{out}");
        assert!(!out.contains("DATA"));
        let fsh = "#version 130\nin DATA {\n\tflat vec2 offset;\n};\n";
        let (out, _) = flatten_text("a.fsh", fsh).unwrap();
        assert!(out.contains("flat in vec2 offset;"), "{out}");
    }

    #[test]
    fn an_unqualified_block_is_left_alone() {
        let text = "out DATA {\n\tvec2 uv;\n};\n";
        assert!(flatten_text("a.vsh", text).is_none());
    }

    #[test]
    fn an_instance_name_is_dropped_from_its_uses() {
        let text = "out DATA {\n\tflat vec3 sun;\n} data_out;\nvoid main() {\n\tdata_out.sun = vec3(1.0);\n}\n";
        let (out, _) = flatten_text("a.vsh", text).unwrap();
        assert!(out.contains("flat out vec3 sun;"), "{out}");
        assert!(out.contains("sun = vec3(1.0);"), "{out}");
        assert!(!out.contains("data_out"));
    }
}
