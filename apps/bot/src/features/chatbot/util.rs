use regex::Regex;
use std::sync::OnceLock;

pub(super) fn strip_self_mention(text: &str) -> String {
    // Replace `[a](b)` by `a` if `a == b`
    static LINK_RE: OnceLock<Regex> = OnceLock::new();
    let link_re = LINK_RE.get_or_init(|| Regex::new(r"\[([^\]]+)\]\(([^)]+)\)").unwrap());

    let mut result = link_re
        .replace_all(text, |caps: &regex::Captures| {
            if caps[1] == caps[2] {
                caps[1].to_string() // Replace with just the text
            } else {
                caps[0].to_string() // Keep the whole markdown
            }
        })
        .into_owned();

    // Remove prefixes
    static PREFIX_RE: OnceLock<Regex> = OnceLock::new();
    let prefix_re = PREFIX_RE.get_or_init(|| {
        Regex::new(r"^(@[\w.]+:\s*|@Orion Hosting:\s*|Orion Hosting:\s*|Content:\s*)").unwrap()
    });

    result = prefix_re.replace(&result, "").into_owned();

    result.trim().to_owned()
}

pub(super) fn truncate_to_chars(s: &str, max: usize) -> &str {
    match s.char_indices().nth(max) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapses_redundant_links() {
        assert_eq!(
            strip_self_mention("see [https://a.dev](https://a.dev)"),
            "see https://a.dev"
        );
    }

    #[test]
    fn keeps_labelled_links() {
        assert_eq!(
            strip_self_mention("see [docs](https://a.dev)"),
            "see [docs](https://a.dev)"
        );
    }

    #[test]
    fn strips_leading_prefixes() {
        for input in [
            "@some.user: hello",
            "@Orion Hosting: hello",
            "Orion Hosting: hello",
            "Content: hello",
        ] {
            assert_eq!(strip_self_mention(input), "hello", "{input}");
        }
    }

    #[test]
    fn strips_only_the_first_prefix() {
        assert_eq!(strip_self_mention("Content: Content: hi"), "Content: hi");
    }

    #[test]
    fn keeps_prefixes_in_the_middle() {
        assert_eq!(strip_self_mention("  say Content: hi  "), "say Content: hi");
    }

    #[test]
    fn truncates_on_char_boundaries() {
        assert_eq!(truncate_to_chars("héllo", 2), "hé");
        assert_eq!(truncate_to_chars("🦀🦀", 1), "🦀");
        assert_eq!(truncate_to_chars("abc", 0), "");
        assert_eq!(truncate_to_chars("abc", 3), "abc");
        assert_eq!(truncate_to_chars("abc", 10), "abc");
    }
}
