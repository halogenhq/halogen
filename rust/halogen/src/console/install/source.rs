//! Edits of the application's own source files: a module declared in its parent, and a provider
//! added to the application's builder with its import.

use crate::console::edit;

/// Declares `pub mod module;`, or `mod module;` unless `public`, in order among the file's top-level
/// modules, or `None` when it has none. A module under an attribute, such as `#[cfg(doctest)] mod
/// docs;` at the end of the file, keeps its place: the declaration goes among the plain ones.
pub(in crate::console) fn declare_module(source: &str, module: &str, public: bool) -> Option<String> {
    let mut lines: Vec<String> = source.lines().map(str::to_owned).collect();
    let modules: Vec<usize> = (0..lines.len()).filter(|&i| module_name(&lines[i]).is_some()).collect();
    if modules.iter().any(|&i| module_name(&lines[i]) == Some(module)) {
        return Some(source.to_owned());
    }
    let plain: Vec<usize> = modules
        .into_iter()
        .filter(|&i| !(edit::attached_start(&lines, i)..i).any(|j| lines[j].trim_start().starts_with("#[")))
        .collect();
    let at = match plain
        .iter()
        .find(|&&i| module_name(&lines[i]).is_some_and(|name| name > module))
    {
        Some(&next) => edit::attached_start(&lines, next),
        None => plain.last()? + 1,
    };
    let visibility = if public { "pub " } else { "" };
    lines.insert(at, format!("{visibility}mod {module};"));
    Some(lines.join("\n") + "\n")
}

/// `name` in a top-level `mod name;` or `pub mod name;` line.
fn module_name(line: &str) -> Option<&str> {
    let line = line.strip_prefix("pub ").unwrap_or(line);
    line.strip_prefix("mod ")?.strip_suffix(';').map(str::trim)
}

/// Adds `providers.add(admin::panel());`, for the panel of the module `admin` or another, to the application's
/// `with_providers`, or a `with_providers` call to the end of the builder chain in `configure`, and imports
/// `crate::admin`.
pub(in crate::console) fn add_provider(source: &str, module: &str) -> Option<String> {
    if source.contains(&format!("{module}::panel()")) {
        return Some(source.to_owned());
    }
    let mut lines: Vec<String> = source.lines().map(str::to_owned).collect();
    let indent = |line: &str| line[..line.len() - line.trim_start().len()].to_owned();

    if let Some(at) = lines
        .iter()
        .position(|line| line.trim_start().starts_with(".with_providers(|"))
    {
        let line = lines[at].trim_end();
        let param = line.split('|').nth(1)?.trim();
        if !line.ends_with('{') || param.is_empty() || param.contains(['(', ':']) {
            return None;
        }
        let close = format!("{}}})", indent(line));
        let end = (at + 1..lines.len()).find(|&i| lines[i].trim_end().starts_with(&close))?;
        let add = format!("{}    {param}.add({module}::panel());", indent(line));
        lines.insert(end, add);
    } else {
        let start = lines.iter().position(|line| {
            let line = line.trim_start();
            line.strip_prefix("pub ").unwrap_or(line).starts_with("fn configure(")
        })?;
        let close = format!("{}}}", indent(&lines[start]));
        let end = (start + 1..lines.len()).find(|&i| lines[i].trim_end() == close)?;
        let chain = (start..end).find(|&i| lines[i].trim_start().starts_with("Application::configure()"))?;
        let last = (chain..end).rfind(|&i| !lines[i].trim().is_empty())?;
        if !lines[last].trim_end().ends_with(')') {
            return None;
        }
        let indent = indent(&lines[chain]) + "    ";
        let call = [
            format!("{indent}.with_providers(|providers| {{"),
            format!("{indent}    providers.add({module}::panel());"),
            format!("{indent}}})"),
        ];
        lines.splice(last + 1..last + 1, call);
    }

    add_import(&mut lines, &format!("use crate::{module};"))?;
    Some(lines.join("\n") + "\n")
}

/// What to paste into `src/app.rs` to register the panel of the module `module`, where [`add_provider`] can't.
pub(in crate::console) fn provider_snippet(module: &str) -> String {
    format!("use crate::{module};\n\n.with_providers(|providers| {{\n    providers.add({module}::panel());\n}})")
}

/// Adds `import` in order among the file's `use crate::` lines, or after its last `use`.
fn add_import(lines: &mut Vec<String>, import: &str) -> Option<()> {
    if lines.iter().any(|line| line == import) {
        return Some(());
    }
    let crate_uses: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i].starts_with("use crate::"))
        .collect();
    if let Some(&next) = crate_uses.iter().find(|&&i| lines[i].as_str() > import) {
        lines.insert(next, import.to_owned());
        return Some(());
    }
    let last = crate_uses
        .last()
        .or((0..lines.len()).rfind(|&i| lines[i].starts_with("use ")).as_ref())
        .copied()?;
    let end = (last..lines.len()).find(|&i| lines[i].contains(';'))?;
    if crate_uses.is_empty() {
        lines.splice(end + 1..end + 1, [String::new(), import.to_owned()]);
    } else {
        lines.insert(end + 1, import.to_owned());
    }
    Some(())
}
