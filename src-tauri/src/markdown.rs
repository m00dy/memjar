use pulldown_cmark::{html, Options, Parser};
use regex::Regex;

/// Render Markdown to sanitized HTML for the editor preview.
///
/// Notes are local files, but they can contain content pasted from the web,
/// so raw HTML from the note is sanitized: script/style blocks, dangerous
/// tags, event-handler attributes and `javascript:` URLs are removed.
pub fn render_markdown(content: &str) -> String {
    // Turn [[wikilinks]] into links the frontend can resolve (e.g.
    // `#wiki=Target`), so notes can navigate to each other.
    let wiki = Regex::new(r"\[\[([^\]]+)\]\]").unwrap();
    let content = wiki
        .replace_all(content, |caps: &regex::Captures| {
            let target = &caps[1];
            format!("[{}](#wiki={})", target, urlencoding::encode(target))
        })
        .to_string();

    let parser = Parser::new_ext(&content, Options::all());
    let mut out = String::new();
    html::push_html(&mut out, parser);
    sanitize_html(&out)
}

fn sanitize_html(input: &str) -> String {
    let mut out = input.to_string();

    // Remove script/style blocks entirely.
    out = Regex::new(r"(?is)<\s*script\b[^>]*>.*?</\s*script\s*>")
        .unwrap()
        .replace_all(&out, "")
        .to_string();
    out = Regex::new(r"(?is)<\s*style\b[^>]*>.*?</\s*style\s*>")
        .unwrap()
        .replace_all(&out, "")
        .to_string();

    // Remove dangerous tags (and their closing tags).
    let dangerous = r"iframe|object|embed|link|meta|base|form|input|button|textarea|select";
    out = Regex::new(&format!(r"(?i)<\s*({})\b[^>]*>", dangerous))
        .unwrap()
        .replace_all(&out, "")
        .to_string();
    out = Regex::new(&format!(r"(?i)</\s*({})\s*>", dangerous))
        .unwrap()
        .replace_all(&out, "")
        .to_string();

    // Strip event-handler attributes (onclick, onerror, ...).
    out = Regex::new(r#"(?i)\s+on[a-z]+\s*=\s*("[^"]*"|'[^']*'|[^\s>]+)"#)
        .unwrap()
        .replace_all(&out, "")
        .to_string();

    // Neutralize javascript: URLs in href/src.
    out = Regex::new(r#"(?i)(["'])\s*javascript:[^"']*"#)
        .unwrap()
        .replace_all(&out, "$1")
        .to_string();

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_basic_markdown() {
        let out = render_markdown("# Hello\n\nSome **bold** text.");
        assert!(out.contains("<h1>Hello</h1>"));
        assert!(out.contains("<strong>bold</strong>"));
    }

    #[test]
    fn strips_scripts_and_styles() {
        let out = render_markdown(
            "hello\n\n<script>alert('xss')</script>\n\n<style>body{}</style>\n\n<img src=x onerror=alert(1)>",
        );
        assert!(!out.contains("<script"));
        assert!(!out.contains("<style"));
        assert!(!out.contains("onerror"));
    }

    #[test]
    fn neutralizes_javascript_urls() {
        let out = render_markdown("[click](javascript:alert(1))");
        assert!(!out.contains("javascript:"));
    }

    #[test]
    fn converts_wikilinks() {
        let out = render_markdown("See [[Other Note]] for details.");
        assert!(out.contains(r##"href="#wiki=Other%20Note""##));
        assert!(out.contains(">Other Note</a>"));
    }

    #[test]
    fn renders_code_blocks() {
        let out = render_markdown("```rust\nfn main() {}\n```");
        assert!(out.contains("<pre><code"));
    }
}
