pub fn split_frontmatter(content: &str) -> (Option<&str>, &str) {
    // 1. is the first line exactly "---"? if not, return None

    let Some((first_line, rest)) = content.split_once('\n') else {
        return (None, content);
    };

    if first_line.trim_end_matches('\r') != "---" {
        return (None, content);
    }

    // 2. walk the following lines, remembering where each starts

    let mut position = 0;

    for line in rest.lines() {
        if line == "---" {
            // 3. closing line found? slice out frontmatter and body
            let frontmatter = &rest[..position];
            let mut body_start = position + line.len();

            if rest[body_start..].starts_with("\r\n") {
                body_start += 2;
            } else if rest[body_start..].starts_with('\n') {
                body_start += 1;
            }

            let body = &rest[body_start..];
            return (Some(frontmatter), body);
        }

        position += line.len();
        if rest[position..].starts_with("\r\n") {
            position += 2;
        } else if rest[position..].starts_with('\n') {
            position += 1;
        }
    }

    // 4. end of file without closing? return None
    (None, content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_note() {
        let note = "---\ntitle: Hello\ntags: [rust]\n---\n# Heading\nBody text.";
        assert_eq!(
            split_frontmatter(note),
            (
                Some("title: Hello\ntags: [rust]\n"),
                "# Heading\nBody text."
            )
        );
    }

    #[test]
    fn no_frontmatter() {
        let note = "# Just a normal note\nNo metadata here.";
        assert_eq!(split_frontmatter(note), (None, note));
    }

    #[test]
    fn blank_line_before_opening() {
        let note = "\n---\ntitle: Invalid\n---\nBody.";
        assert_eq!(split_frontmatter(note), (None, note));
    }

    #[test]
    fn horizontal_rule_in_body() {
        let note = "---\ntitle: Note\n---\nFirst paragraph.\n\n---\n\nSecond paragraph.";
        assert_eq!(
            split_frontmatter(note),
            (
                Some("title: Note\n"),
                "First paragraph.\n\n---\n\nSecond paragraph."
            )
        );
    }

    #[test]
    fn unclosed_frontmatter() {
        let note = "---\ntitle: Unfinished\n# Body without closing delimiter";
        assert_eq!(split_frontmatter(note), (None, note));
    }

    #[test]
    fn crlf_line_endings() {
        let note = "---\r\ntitle: Windows Note\r\n---\r\nLine 1\r\nLine 2";
        assert_eq!(
            split_frontmatter(note),
            (Some("title: Windows Note\r\n"), "Line 1\r\nLine 2")
        );
    }

    #[test]
    fn empty_frontmatter() {
        let note = "---\n---\nBody right after empty frontmatter.";
        assert_eq!(
            split_frontmatter(note),
            (Some(""), "Body right after empty frontmatter.")
        );
    }
}
