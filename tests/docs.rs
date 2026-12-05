//! Checks the documentation's structure: every page has consistent front
//! matter, appears in the site navigation, and is compiled as a doctest.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const STATUSES: [&str; 3] = ["current", "draft", "planned"];

/// The `category` each directory under `docs/` must carry.
const CATEGORIES: [(&str, &str); 8] = [
    ("", "overview"),
    ("architecture", "architecture"),
    ("concepts", "concept"),
    ("modules", "module"),
    ("guides", "guide"),
    ("integration", "integration"),
    ("reference", "reference"),
    ("roadmap", "roadmap"),
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Every Markdown file under `docs/`, as a path relative to it with
/// forward slashes, sorted.
fn pages() -> Vec<String> {
    fn walk(directory: &Path, base: &Path, found: &mut Vec<String>) {
        for entry in fs::read_dir(directory).expect("a readable docs directory") {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                walk(&path, base, found);
            } else if path.extension().is_some_and(|extension| extension == "md") {
                let relative = path.strip_prefix(base).expect("a path under docs");
                found.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let base = root().join("docs");
    let mut found = Vec::new();
    walk(&base, &base, &mut found);
    found.sort();
    found
}

fn read(relative: &str) -> String {
    fs::read_to_string(root().join(relative)).unwrap_or_else(|_| panic!("{relative} is readable"))
}

/// The lines between the opening and closing `---` of a page.
fn front_matter(page: &str, text: &str) -> Vec<String> {
    let mut lines = text.lines();
    assert_eq!(
        lines.next(),
        Some("---"),
        "{page}: front matter must open the file"
    );
    let block: Vec<String> = lines
        .by_ref()
        .take_while(|line| *line != "---")
        .map(str::to_owned)
        .collect();
    assert!(
        text.lines().skip(1).any(|line| line == "---"),
        "{page}: front matter is not closed"
    );
    block
}

fn field<'a>(block: &'a [String], key: &str) -> Option<&'a str> {
    let prefix = format!("{key}:");
    block
        .iter()
        .find_map(|line| line.strip_prefix(&prefix))
        .map(str::trim)
}

#[test]
fn the_required_sections_exist() {
    let pages = pages();
    for (directory, _) in CATEGORIES {
        let prefix = if directory.is_empty() {
            String::new()
        } else {
            format!("{directory}/")
        };
        assert!(
            pages.iter().any(|page| page.starts_with(&prefix)),
            "no page under docs/{directory}"
        );
    }
    assert!(pages.contains(&"index.md".to_owned()));
}

#[test]
fn every_page_has_consistent_front_matter() {
    for page in pages() {
        let text = read(&format!("docs/{page}"));
        let block = front_matter(&page, &text);

        let keys: Vec<&str> = block
            .iter()
            .filter(|line| !line.starts_with(' ') && !line.is_empty())
            .filter_map(|line| line.split(':').next())
            .collect();
        assert_eq!(
            keys,
            ["title", "description", "status", "category", "tags"],
            "{page}: front matter keys, in order"
        );

        let title = field(&block, "title").expect("a title");
        assert!(!title.is_empty(), "{page}: empty title");

        let description = field(&block, "description").expect("a description");
        assert!(description.len() >= 20, "{page}: description too short");
        assert!(
            description.ends_with('.'),
            "{page}: description must be a sentence"
        );

        let status = field(&block, "status").expect("a status");
        assert!(
            STATUSES.contains(&status),
            "{page}: unknown status {status:?}"
        );

        let directory = page.rsplit_once('/').map_or("", |(directory, _)| directory);
        let expected = CATEGORIES
            .iter()
            .find(|(name, _)| *name == directory)
            .unwrap_or_else(|| panic!("{page}: unexpected directory {directory:?}"))
            .1;
        assert_eq!(
            field(&block, "category"),
            Some(expected),
            "{page}: category"
        );

        let tags: Vec<&str> = block
            .iter()
            .skip_while(|line| *line != "tags:")
            .skip(1)
            .map(|line| {
                line.strip_prefix("  - ")
                    .unwrap_or_else(|| panic!("{page}: malformed tag {line:?}"))
            })
            .collect();
        assert!(!tags.is_empty(), "{page}: no tags");
        for tag in tags {
            assert!(
                tag.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "{page}: tag {tag:?} must be lower-case words joined by hyphens"
            );
        }

        // The body starts with a level-one heading.
        let heading = text
            .lines()
            .skip(1)
            .skip_while(|line| *line != "---")
            .skip(1)
            .find(|line| !line.is_empty())
            .unwrap_or_default();
        assert!(
            heading.starts_with("# "),
            "{page}: body must start with a heading"
        );
    }
}

/// A page that documents planned work opens with a bold statement of
/// that fact, so that a reader who lands mid-site is not misled.
#[test]
fn planned_pages_open_with_a_status_statement() {
    for page in pages() {
        let text = read(&format!("docs/{page}"));
        let block = front_matter(&page, &text);
        if field(&block, "status") != Some("planned") {
            continue;
        }
        let first_paragraph = text
            .lines()
            .skip_while(|line| !line.starts_with("# "))
            .skip(1)
            .find(|line| !line.is_empty())
            .unwrap_or_default();
        assert!(
            first_paragraph.starts_with("**"),
            "{page}: a planned page must open with a bold statement that its subject is not implemented"
        );
    }
}

#[test]
fn every_page_is_in_the_navigation() {
    let config = read("mkdocs.yml");
    let navigation: BTreeSet<&str> = config
        .lines()
        .skip_while(|line| *line != "nav:")
        .skip(1)
        .filter_map(|line| line.trim().strip_prefix("- "))
        .map(|entry| entry.rsplit_once(": ").map_or(entry, |(_, path)| path))
        .filter(|entry| entry.ends_with(".md"))
        .collect();
    let pages = pages();
    let on_disk: BTreeSet<&str> = pages.iter().map(String::as_str).collect();
    assert_eq!(navigation, on_disk, "mkdocs.yml nav and docs/ differ");
}

#[test]
fn every_page_is_compiled_as_a_doctest() {
    let library = read("src/lib.rs");
    let compiled: BTreeSet<&str> = library
        .lines()
        .filter_map(|line| line.trim().split_once("= \""))
        .filter_map(|(_, rest)| rest.strip_suffix("\";"))
        .filter(|path| path.ends_with(".md") && !path.starts_with("../"))
        .collect();
    let pages = pages();
    let on_disk: BTreeSet<&str> = pages.iter().map(String::as_str).collect();
    assert_eq!(
        compiled, on_disk,
        "the pages! list in src/lib.rs and docs/ differ"
    );
}

/// Rust examples on the site are whole programs, because they are
/// compiled exactly as written.
#[test]
fn rust_examples_are_complete_programs() {
    for page in pages() {
        let text = read(&format!("docs/{page}"));
        let mut blocks = text.split("```rust\n").skip(1);
        for (index, block) in blocks.by_ref().enumerate() {
            let code = block.split("```").next().unwrap_or_default();
            assert!(
                code.contains("fn main()"),
                "{page}: Rust example {} has no main",
                index + 1
            );
        }
    }
}
