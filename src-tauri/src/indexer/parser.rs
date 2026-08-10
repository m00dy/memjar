use crate::models::note::{NoteFrontmatter, ParsedLink, ParsedNote};
use crate::models::task::ParsedTask;
use regex::Regex;

/// Parse a Markdown file string into structured data: frontmatter, tasks, links.
pub fn parse_markdown(raw: &str) -> ParsedNote {
    let (frontmatter, content) = parse_frontmatter(raw);
    let tasks = parse_tasks(raw);
    let links = parse_links(&content);

    ParsedNote {
        frontmatter,
        content,
        tasks,
        links,
    }
}

/// Extract YAML frontmatter between --- delimiters.
fn parse_frontmatter(raw: &str) -> (NoteFrontmatter, String) {
    let trimmed = raw.trim_start();
    if !trimmed.starts_with("---") {
        return (NoteFrontmatter::default(), raw.to_string());
    }

    // Find the closing ---
    if let Some(end_idx) = trimmed[3..].find("\n---") {
        let yaml_str = &trimmed[3..end_idx + 3];
        let content_start = end_idx + 3 + 4; // skip the closing "---\n"
        let content = if content_start < trimmed.len() {
            trimmed[content_start..].trim_start_matches('\n').to_string()
        } else {
            String::new()
        };

        let fm = parse_yaml_frontmatter(yaml_str);
        (fm, content)
    } else {
        (NoteFrontmatter::default(), raw.to_string())
    }
}

fn parse_yaml_frontmatter(yaml: &str) -> NoteFrontmatter {
    let mut fm = NoteFrontmatter::default();

    for line in yaml.lines() {
        let line = line.trim();
        if let Some((key, value)) = line.split_once(':') {
            let key = key.trim();
            let value = value.trim();
            match key {
                "id" => fm.id = Some(value.to_string()),
                "title" => fm.title = Some(value.to_string()),
                "project" => fm.project = Some(value.to_string()),
                "createdAt" => fm.created_at = Some(value.to_string()),
                "updatedAt" => fm.updated_at = Some(value.to_string()),
                "archived" => fm.archived = Some(value == "true"),
                "pinned" => fm.pinned = Some(value == "true"),
                "status" => fm.status = Some(value.to_string()),
                "source" => fm.source = Some(value.to_string()),
                "reviewAt" => fm.review_at = Some(value.to_string()),
                "template" => fm.template = Some(value == "true"),
                "due" => fm.due = Some(value.to_string()),
                "priority" => fm.priority = Some(value.to_string()),
                "tags" => {
                    // Parse [tag1, tag2] or tag1, tag2
                    let cleaned = value.trim_start_matches('[').trim_end_matches(']');
                    let tags: Vec<String> = cleaned
                        .split(',')
                        .map(|t| t.trim().to_string())
                        .filter(|t| !t.is_empty())
                        .collect();
                    if !tags.is_empty() {
                        fm.tags = Some(tags);
                    }
                }
                "aliases" => {
                    let cleaned = value.trim_start_matches('[').trim_end_matches(']');
                    let aliases: Vec<String> = cleaned
                        .split(',')
                        .map(|t| t.trim().to_string())
                        .filter(|t| !t.is_empty())
                        .collect();
                    if !aliases.is_empty() {
                        fm.aliases = Some(aliases);
                    }
                }
                _ => {}
            }
        }
    }

    fm
}

/// Parse tasks from Markdown checkbox lines.
/// Handles: `- [ ] Task text` and `- [x] Done task`
/// Also parses indented metadata lines like `  due:: 2026-04-18`
fn parse_tasks(raw: &str) -> Vec<ParsedTask> {
    let mut tasks = Vec::new();
    let lines: Vec<&str> = raw.lines().collect();
    let mut in_code_block = false;

    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];

        // Track fenced code blocks to avoid false positives
        if line.trim_start().starts_with("```") {
            in_code_block = !in_code_block;
            i += 1;
            continue;
        }

        if in_code_block {
            i += 1;
            continue;
        }

        // Match checkbox pattern: `- [ ] text` or `- [x] text` or `- [X] text`
        let trimmed = line.trim_start();
        let is_unchecked = trimmed.starts_with("- [ ] ");
        let is_checked = trimmed.starts_with("- [x] ") || trimmed.starts_with("- [X] ");

        if is_unchecked || is_checked {
            let text = if is_unchecked {
                trimmed[6..].trim().to_string()
            } else {
                trimmed[6..].trim().to_string()
            };

            let line_number = i + 1; // 1-indexed

            // Parse metadata from indented lines following the task
            let mut due = None;
            let mut scheduled = None;
            let mut recurrence = None;
            let mut completed_at = None;
            let mut priority = None;
            let mut status = None;
            let mut project = None;
            let mut tags = None;
            let mut assignee = None;

            let mut j = i + 1;
            while j < lines.len() {
                let meta_line = lines[j].trim();
                if meta_line.is_empty() || (!meta_line.contains("::") && !lines[j].starts_with("  ")) {
                    break;
                }
                if let Some((mkey, mval)) = meta_line.split_once("::") {
                    let mkey = mkey.trim();
                    let mval = mval.trim();
                    match mkey {
                        "due" => due = Some(mval.to_string()),
                        "scheduled" => scheduled = Some(mval.to_string()),
                        "recur" => recurrence = Some(mval.to_string()),
                        "completed" => completed_at = Some(mval.to_string()),
                        "priority" => priority = Some(mval.to_string()),
                        "status" => status = Some(mval.to_string()),
                        "project" => project = Some(mval.to_string()),
                        "assignee" => assignee = Some(mval.to_string()),
                        "tags" => {
                            let cleaned = mval.trim_start_matches('[').trim_end_matches(']');
                            let t: Vec<String> = cleaned
                                .split(',')
                                .map(|t| t.trim().to_string())
                                .filter(|t| !t.is_empty())
                                .collect();
                            if !t.is_empty() {
                                tags = Some(t);
                            }
                        }
                        _ => {}
                    }
                } else {
                    break;
                }
                j += 1;
            }

            tasks.push(ParsedTask {
                text,
                checked: is_checked,
                line_number,
                due,
                scheduled,
                recurrence,
                completed_at,
                priority,
                status,
                project,
                tags,
                assignee,
            });

            i = j;
            continue;
        }

        i += 1;
    }

    tasks
}

/// Parse wikilinks [[Target]] and standard Markdown links [text](target.md)
fn parse_links(content: &str) -> Vec<ParsedLink> {
    let mut links = Vec::new();

    // Wikilinks: [[Note Name]]
    let wiki_re = Regex::new(r"\[\[([^\]]+)\]\]").unwrap();
    for cap in wiki_re.captures_iter(content) {
        if let Some(target) = cap.get(1) {
            links.push(ParsedLink {
                raw_target: target.as_str().to_string(),
                link_type: "wiki".to_string(),
            });
        }
    }

    // Markdown links: [text](path.md) — only internal .md links
    let md_re = Regex::new(r"\[([^\]]*)\]\(([^)]+\.md)\)").unwrap();
    for cap in md_re.captures_iter(content) {
        if let Some(target) = cap.get(2) {
            let target_str = target.as_str();
            // Skip external URLs
            if !target_str.starts_with("http://") && !target_str.starts_with("https://") {
                links.push(ParsedLink {
                    raw_target: target_str.to_string(),
                    link_type: "markdown".to_string(),
                });
            }
        }
    }

    links
}

impl Default for NoteFrontmatter {
    fn default() -> Self {
        NoteFrontmatter {
            id: None,
            title: None,
            project: None,
            tags: None,
            created_at: None,
            updated_at: None,
            archived: None,
            pinned: None,
            aliases: None,
            status: None,
            source: None,
            review_at: None,
            template: None,
            due: None,
            priority: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_task() {
        let md = "# Test\n- [ ] Buy groceries\n- [x] Done task\n";
        let parsed = parse_markdown(md);
        assert_eq!(parsed.tasks.len(), 2);
        assert_eq!(parsed.tasks[0].text, "Buy groceries");
        assert!(!parsed.tasks[0].checked);
        assert!(parsed.tasks[1].checked);
    }

    #[test]
    fn test_parse_task_with_metadata() {
        let md = "- [ ] Review checkout flow\n  due:: 2026-04-18\n  priority:: high\n  status:: next\n";
        let parsed = parse_markdown(md);
        assert_eq!(parsed.tasks.len(), 1);
        assert_eq!(parsed.tasks[0].due, Some("2026-04-18".to_string()));
        assert_eq!(parsed.tasks[0].priority, Some("high".to_string()));
        assert_eq!(parsed.tasks[0].status, Some("next".to_string()));
    }

    #[test]
    fn test_parse_frontmatter() {
        let md = "---\nid: note_01\ntitle: Launch plan\nproject: samebatch\ntags: [ops, launch]\n---\n# Content\n";
        let parsed = parse_markdown(md);
        assert_eq!(parsed.frontmatter.id, Some("note_01".to_string()));
        assert_eq!(parsed.frontmatter.title, Some("Launch plan".to_string()));
        assert_eq!(parsed.frontmatter.tags, Some(vec!["ops".to_string(), "launch".to_string()]));
    }

    #[test]
    fn test_parse_wikilinks() {
        let md = "See [[Other Note]] and [[Project Plan]] for details.";
        let parsed = parse_markdown(md);
        assert_eq!(parsed.links.len(), 2);
        assert_eq!(parsed.links[0].raw_target, "Other Note");
        assert_eq!(parsed.links[0].link_type, "wiki");
    }

    #[test]
    fn test_task_not_in_code_block() {
        let md = "```\n- [ ] Not a real task\n```\n- [ ] Real task\n";
        let parsed = parse_markdown(md);
        assert_eq!(parsed.tasks.len(), 1);
        assert_eq!(parsed.tasks[0].text, "Real task");
    }

    #[test]
    fn test_no_frontmatter() {
        let md = "# Just a heading\nSome content.\n";
        let parsed = parse_markdown(md);
        assert!(parsed.frontmatter.id.is_none());
        assert_eq!(parsed.content, md);
    }

    #[test]
    fn test_plain_checkbox_no_metadata() {
        let md = "- [ ] Simple task\n";
        let parsed = parse_markdown(md);
        assert_eq!(parsed.tasks.len(), 1);
        assert!(parsed.tasks[0].due.is_none());
        assert!(parsed.tasks[0].priority.is_none());
    }

    #[test]
    fn test_parse_completed_metadata() {
        let md = "- [x] Finished task\n  completed:: 2026-08-10\n";
        let parsed = parse_markdown(md);
        assert_eq!(parsed.tasks.len(), 1);
        assert!(parsed.tasks[0].checked);
        assert_eq!(
            parsed.tasks[0].completed_at,
            Some("2026-08-10".to_string())
        );
    }

    #[test]
    fn test_parse_recurrence_metadata() {
        let md = "- [ ] Water plants\n  due:: 2026-08-10\n  recur:: weekly\n";
        let parsed = parse_markdown(md);
        assert_eq!(parsed.tasks.len(), 1);
        assert_eq!(
            parsed.tasks[0].recurrence,
            Some("weekly".to_string())
        );
        assert_eq!(parsed.tasks[0].due, Some("2026-08-10".to_string()));
    }
}
