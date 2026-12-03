//! Small, line-based edits of the host's source files. Each one returns `None` when the file isn't
//! laid out as expected, so that the command prints the line to add instead of guessing.

/// Whether `source` declares `struct name`.
pub fn declares_struct(source: &str, name: &str) -> bool {
    struct_start(source, name).is_some()
}

/// Inserts `item` on its own line after the declaration of `struct name`.
pub fn insert_after_struct(source: &str, name: &str, item: &str) -> Option<String> {
    let start = struct_start(source, name)?;
    let open = start + source[start..].find(['{', ';'])?;
    if source.as_bytes()[open] != b'{' {
        return None;
    }
    let end = closing_brace(source, open)?;
    let (head, tail) = source.split_at(end + 1);
    let tail = if tail.is_empty() { "\n" } else { tail };
    Some(format!("{head}\n\n{item}{tail}"))
}

/// Declares `mod module;` and exports `pub use module::item;`, each in order among the others,
/// unless the file has them already.
pub fn add_module(source: &str, module: &str, item: &str) -> String {
    let mut lines: Vec<String> = source.lines().map(str::to_owned).collect();
    let declared = lines.iter().any(|line| module_name(line) == Some(module));
    let exported = exports(&lines, module, item);
    if declared && exported {
        return source.to_owned();
    }

    if !declared {
        let declaration = format!("mod {module};");
        let modules: Vec<usize> = (0..lines.len()).filter(|&i| module_name(&lines[i]).is_some()).collect();
        match modules
            .iter()
            .find(|&&i| module_name(&lines[i]).is_some_and(|name| name > module))
        {
            Some(&at) => lines.insert(attached_start(&lines, at), declaration),
            None => match modules.last() {
                Some(&last) => lines.insert(last + 1, declaration),
                None => {
                    let at = preamble_end(&lines);
                    lines.insert(at, declaration);
                    if lines.get(at + 1).is_some_and(|line| !line.trim().is_empty()) {
                        lines.insert(at + 1, String::new());
                    }
                }
            },
        }
    }

    if !exported {
        let export = format!("pub use {module}::{item};");
        let exports: Vec<usize> = (0..lines.len()).filter(|&i| lines[i].starts_with("pub use ")).collect();
        match exports.iter().find(|&&i| lines[i] > export) {
            Some(&at) => lines.insert(attached_start(&lines, at), export),
            None => match exports.last() {
                Some(&last) => {
                    let end = (last..lines.len()).find(|&i| lines[i].contains(';')).unwrap_or(last);
                    lines.insert(end + 1, export);
                }
                None => {
                    let last_module = (0..lines.len())
                        .rfind(|&i| module_name(&lines[i]).is_some())
                        .unwrap_or(0);
                    lines.insert(last_module + 1, String::new());
                    lines.insert(last_module + 2, export);
                    if lines.get(last_module + 3).is_some_and(|line| !line.trim().is_empty()) {
                        lines.insert(last_module + 3, String::new());
                    }
                }
            },
        }
    }
    lines.join("\n") + "\n"
}

/// Whether a `pub use module::..;` statement, on one line or several, exports `item` or everything.
fn exports(lines: &[String], module: &str, item: &str) -> bool {
    let prefix = format!("pub use {module}::");
    (0..lines.len())
        .filter(|&i| lines[i].trim_start().starts_with(&prefix))
        .any(|start| {
            let end = (start..lines.len()).find(|&i| lines[i].contains(';')).unwrap_or(start);
            let statement = lines[start..=end].join(" ");
            let path = &statement[statement.find(&prefix).unwrap_or(0) + prefix.len()..];
            path.contains('*')
                || path
                    .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .any(|word| word == item)
        })
}

/// The first line of the item at `at`, above the attributes and doc comments attached to it.
pub fn attached_start(lines: &[String], at: usize) -> usize {
    (0..at)
        .rev()
        .take_while(|&i| {
            let line = lines[i].trim_start();
            line.starts_with("#[") || line.starts_with("///")
        })
        .last()
        .unwrap_or(at)
}

/// Adds `.resource(resources::Resource::new())` to the panel: after its last `.resource(..)`, or
/// else after `Panel::new(..)`.
pub fn add_resource(source: &str, resource: &str) -> Option<String> {
    if source.contains(&format!("resources::{resource}")) {
        return Some(source.to_owned());
    }
    let lines: Vec<&str> = source.lines().collect();
    let indent = |line: &str| line[..line.len() - line.trim_start().len()].to_owned();
    let (at, indent) = lines
        .iter()
        .rposition(|line| line.trim_start().starts_with(".resource(") && is_balanced(line))
        .map(|i| (i, indent(lines[i])))
        .or_else(|| {
            lines
                .iter()
                .rposition(|line| line.contains("Panel::new(") && is_balanced(line))
                .map(|i| (i, indent(lines[i]) + "    "))
        })?;

    let anchor = lines[at].trim_end();
    let (anchor, semicolon) = match anchor.strip_suffix(';') {
        Some(anchor) => (anchor, ";"),
        None => (anchor, ""),
    };
    let mut out: Vec<String> = lines.iter().map(|line| (*line).to_owned()).collect();
    out[at] = anchor.to_owned();
    out.insert(
        at + 1,
        format!("{indent}.resource(resources::{resource}::new()){semicolon}"),
    );
    Some(out.join("\n") + "\n")
}

/// Declares `pub mod name;` unless the file declares it already.
pub fn add_public_module(source: &str, name: &str) -> String {
    let mut lines: Vec<String> = source.lines().map(str::to_owned).collect();
    if lines.iter().any(|line| module_name(line) == Some(name)) {
        return source.to_owned();
    }
    let at = preamble_end(&lines);
    lines.insert(at, format!("pub mod {name};"));
    if lines
        .get(at + 1)
        .is_some_and(|line| !line.trim().is_empty() && module_name(line).is_none())
    {
        lines.insert(at + 1, String::new());
    }
    lines.join("\n") + "\n"
}

/// `name` in a `mod name;` or `pub mod name;` line.
fn module_name(line: &str) -> Option<&str> {
    let line = line.trim();
    let line = line.strip_prefix("pub ").unwrap_or(line);
    line.strip_prefix("mod ")?.strip_suffix(';').map(str::trim)
}

/// The line after a file's inner doc comments and attributes.
fn preamble_end(lines: &[String]) -> usize {
    let end = lines
        .iter()
        .position(|line| !(line.starts_with("//!") || line.starts_with("#![")))
        .unwrap_or(lines.len());
    if end > 0 && lines.get(end).is_some_and(|line| line.trim().is_empty()) {
        end + 1
    } else {
        end
    }
}

fn is_balanced(line: &str) -> bool {
    line.matches('(').count() == line.matches(')').count()
}

/// The offset of the `struct` keyword that declares `name`.
fn struct_start(source: &str, name: &str) -> Option<usize> {
    let needle = format!("struct {name}");
    source.match_indices(&needle).map(|(i, _)| i).find(|&i| {
        let before = source[..i].chars().next_back();
        let after = source[i + needle.len()..].chars().next();
        before.is_none_or(char::is_whitespace) && after.is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
    })
}

/// The offset of the brace that closes the one at `open`, past comments and string literals.
pub fn closing_brace(source: &str, open: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let (mut depth, mut i) = (0usize, open);
    while i < bytes.len() {
        match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                i = source[i..].find('\n').map_or(bytes.len(), |n| i + n);
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                i = source[i + 2..].find("*/").map_or(bytes.len(), |n| i + n + 3);
            }
            b'"' => {
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' {
                    i += if bytes[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_the_columns_line_after_the_model() {
        let source =
            "#[model]\npub struct Tag {\n    /// Shown as `{name}`.\n    pub name: String, // }\n}\n\nimpl Tag {}\n";
        let edited = insert_after_struct(source, "Tag", "halogen::columns!(Tag);").unwrap();
        assert_eq!(
            edited,
            "#[model]\npub struct Tag {\n    /// Shown as `{name}`.\n    pub name: String, // }\n}\n\nhalogen::columns!(Tag);\n\nimpl Tag {}\n"
        );
        let last = insert_after_struct("pub struct Tag {\n}", "Tag", "halogen::columns!(Tag);").unwrap();
        assert_eq!(last, "pub struct Tag {\n}\n\nhalogen::columns!(Tag);\n");
        assert!(insert_after_struct("pub struct TagPolicy;\n", "Tag", "x").is_none());
        assert!(insert_after_struct("pub struct Tag;\n", "Tag", "x").is_none());
    }

    #[test]
    fn finds_struct_declarations_by_whole_name() {
        assert!(declares_struct("pub struct TagPolicy;", "TagPolicy"));
        assert!(!declares_struct("pub struct TagPolicyExt;", "TagPolicy"));
        assert!(!declares_struct("pub struct MyTagPolicy;", "TagPolicy"));
    }

    #[test]
    fn adds_modules_in_order() {
        let source =
            "mod categories;\nmod users;\n\npub use categories::CategoryResource;\npub use users::UserResource;\n";
        assert_eq!(
            add_module(source, "tags", "TagResource"),
            "mod categories;\nmod tags;\nmod users;\n\npub use categories::CategoryResource;\npub use tags::TagResource;\npub use users::UserResource;\n"
        );
        assert_eq!(
            add_module(source, "zebras", "ZebraResource"),
            "mod categories;\nmod users;\nmod zebras;\n\npub use categories::CategoryResource;\npub use users::UserResource;\npub use zebras::ZebraResource;\n"
        );
        assert_eq!(add_module(source, "users", "UserResource"), source);
        assert_eq!(
            add_module("", "tags", "TagResource"),
            "mod tags;\n\npub use tags::TagResource;\n"
        );
        let multiline = "mod post;\n\npub use post::{\n    Post, PostPolicy,\n};\n";
        assert_eq!(
            add_module(multiline, "tag", "TagPolicy"),
            "mod post;\nmod tag;\n\npub use post::{\n    Post, PostPolicy,\n};\npub use tag::TagPolicy;\n"
        );
    }

    #[test]
    fn exports_the_item_of_a_module_declared_already() {
        assert_eq!(
            add_module(
                "mod admin;\nmod post;\n\npub use post::PostPolicy;\n",
                "admin",
                "AdminPolicy"
            ),
            "mod admin;\nmod post;\n\npub use admin::AdminPolicy;\npub use post::PostPolicy;\n"
        );
        assert_eq!(
            add_module("mod admin;\n", "admin", "AdminPolicy"),
            "mod admin;\n\npub use admin::AdminPolicy;\n"
        );
        for exported in [
            "mod admin;\n\npub use admin::{AdminPolicy, Other};\n",
            "mod admin;\n\npub use admin::{\n    Other,\n    AdminPolicy,\n};\n",
            "mod admin;\n\npub use admin::*;\n",
        ] {
            assert_eq!(add_module(exported, "admin", "AdminPolicy"), exported);
        }
        assert_eq!(
            add_module("mod admin;\n\npub use admin::AdminPolicyExt;\n", "admin", "AdminPolicy"),
            "mod admin;\n\npub use admin::AdminPolicy;\npub use admin::AdminPolicyExt;\n"
        );
    }

    #[test]
    fn keeps_attributes_with_the_items_they_belong_to() {
        let source = "mod category;\n#[path = \"custom_post.rs\"]\nmod post;\n\npub use category::Category;\n#[cfg(feature = \"posts\")]\npub use post::Post;\n";
        assert_eq!(
            add_module(source, "file", "File"),
            "mod category;\nmod file;\n#[path = \"custom_post.rs\"]\nmod post;\n\npub use category::Category;\npub use file::File;\n#[cfg(feature = \"posts\")]\npub use post::Post;\n"
        );
    }

    #[test]
    fn registers_a_resource_after_the_last_one() {
        let source = "pub fn panel() -> Panel<User> {\n    Panel::new(AdminPolicy::view_panel)\n        .resource(resources::UserResource::new())\n}\n";
        assert_eq!(
            add_resource(source, "TagResource").unwrap(),
            "pub fn panel() -> Panel<User> {\n    Panel::new(AdminPolicy::view_panel)\n        .resource(resources::UserResource::new())\n        .resource(resources::TagResource::new())\n}\n"
        );
        assert_eq!(add_resource(source, "UserResource").unwrap(), source);

        let bare = "fn panel() -> Panel<User> {\n    let panel = Panel::new(AdminPolicy::view_panel);\n    panel\n}\n";
        assert_eq!(
            add_resource(bare, "TagResource").unwrap(),
            "fn panel() -> Panel<User> {\n    let panel = Panel::new(AdminPolicy::view_panel)\n        .resource(resources::TagResource::new());\n    panel\n}\n"
        );
        assert!(add_resource("fn panel() {}\n", "TagResource").is_none());
    }

    #[test]
    fn declares_the_resources_module_once() {
        assert_eq!(
            add_public_module("use halogen::Panel;\n", "resources"),
            "pub mod resources;\n\nuse halogen::Panel;\n"
        );
        let declared = "pub mod resources;\n\nuse halogen::Panel;\n";
        assert_eq!(add_public_module(declared, "resources"), declared);
        assert_eq!(
            add_public_module("//! The panel.\n\nmod other;\n", "resources"),
            "//! The panel.\n\npub mod resources;\nmod other;\n"
        );
    }
}
