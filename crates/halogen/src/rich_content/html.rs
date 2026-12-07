//! TipTap's JSON document as the HTML that the editor writes for it, which the renderer then
//! sanitizes as it sanitizes stored HTML.

use serde_json::Value;

use crate::form::TextColor;
use crate::form::fields::rich_editor::{escape, opening_tag};

/// The HTML of `document`, a TipTap JSON document, as the editor's `getHTML` writes it. A node that
/// the editor doesn't write, such as a plugin's, keeps only its content.
pub(super) fn document(document: &Value, colors: &[TextColor]) -> String {
    let mut html = String::new();
    node(document, colors, &mut html);
    html
}

fn node(node: &Value, colors: &[TextColor], html: &mut String) {
    let attr = |name: &str| node.get("attrs").and_then(|attrs| attrs.get(name));
    let text = |name: &str| attr(name).and_then(Value::as_str).map(str::to_owned);
    let number = |name: &str| attr(name).and_then(Value::as_u64).map(|value| value.to_string());
    let align = || {
        text("textAlign")
            .map(|align| vec![("style".to_owned(), format!("text-align: {align}"))])
            .unwrap_or_default()
    };
    let element: Option<(String, Vec<(String, String)>)> = match node.get("type").and_then(Value::as_str) {
        Some("text") => {
            marked_text(node, colors, html);
            return;
        }
        Some("paragraph") => Some(("p".into(), align())),
        Some("heading") => {
            let level = attr("level")
                .and_then(Value::as_u64)
                .filter(|level| (1..=6).contains(level));
            Some((format!("h{}", level.unwrap_or(1)), align()))
        }
        Some("blockquote") => Some(("blockquote".into(), Vec::new())),
        Some("bulletList") => Some(("ul".into(), Vec::new())),
        Some("orderedList") => Some((
            "ol".into(),
            number("start")
                .filter(|start| start != "1")
                .map(|start| vec![("start".to_owned(), start)])
                .unwrap_or_default(),
        )),
        Some("listItem") => Some(("li".into(), Vec::new())),
        Some("codeBlock") => {
            html.push_str("<pre><code>");
            children(node, colors, html);
            html.push_str("</code></pre>");
            return;
        }
        Some("horizontalRule") => {
            html.push_str("<hr>");
            return;
        }
        Some("hardBreak") => {
            html.push_str("<br>");
            return;
        }
        Some("image") => {
            let attributes: Vec<(String, String)> =
                [("src", "src"), ("alt", "alt"), ("title", "title"), ("id", "data-id")]
                    .into_iter()
                    .filter_map(|(key, name)| Some((name.to_owned(), text(key)?)))
                    .chain(
                        ["width", "height"]
                            .into_iter()
                            .filter_map(|name| Some((name.to_owned(), number(name)?))),
                    )
                    .collect();
            html.push_str(&opening_tag("img", &attributes));
            return;
        }
        Some("lead") => Some(("div".into(), vec![("class".to_owned(), "lead".to_owned())])),
        Some("details") => Some(("details".into(), Vec::new())),
        Some("detailsSummary") => Some(("summary".into(), Vec::new())),
        Some("detailsContent") => Some(("div".into(), vec![data_type("detailsContent")])),
        Some("table") => {
            html.push_str("<table><tbody>");
            children(node, colors, html);
            html.push_str("</tbody></table>");
            return;
        }
        Some("tableRow") => Some(("tr".into(), Vec::new())),
        Some(cell @ ("tableCell" | "tableHeader")) => Some((
            if cell == "tableCell" { "td" } else { "th" }.into(),
            ["colspan", "rowspan"]
                .into_iter()
                .filter_map(|name| Some((name.to_owned(), number(name)?)))
                .collect(),
        )),
        Some("grid") => Some((
            "div".into(),
            vec![
                data_type("grid"),
                ("data-cols".to_owned(), number("cols").unwrap_or_else(|| "2".to_owned())),
            ],
        )),
        Some("gridColumn") => Some(("div".into(), vec![data_type("gridColumn")])),
        Some("customBlock") => {
            let config = attr("config").map(Value::to_string).unwrap_or_default();
            let attributes = [
                data_type("customBlock"),
                ("data-id".to_owned(), text("id").unwrap_or_default()),
                ("data-config".to_owned(), config),
            ];
            html.push_str(&opening_tag("div", &attributes));
            html.push_str("</div>");
            return;
        }
        Some("mention") => {
            let label = text("label").unwrap_or_default();
            let id = attr("id").map(|id| id.as_str().map_or_else(|| id.to_string(), str::to_owned));
            let attributes = [
                data_type("mention"),
                ("data-id".to_owned(), id.unwrap_or_default()),
                ("data-label".to_owned(), label.clone()),
                ("data-mention-suggestion-char".to_owned(), "@".to_owned()),
            ];
            html.push_str(&opening_tag("span", &attributes));
            html.push_str(&escape(&format!("@{label}")));
            html.push_str("</span>");
            return;
        }
        Some("mergeTag") => {
            let id = text("id").unwrap_or_default();
            html.push_str(&opening_tag(
                "span",
                &[data_type("mergeTag"), ("data-id".to_owned(), id.clone())],
            ));
            html.push_str(&escape(&format!("{{{{ {id} }}}}")));
            html.push_str("</span>");
            return;
        }
        _ => None,
    };
    match element {
        Some((name, attributes)) => {
            html.push_str(&opening_tag(&name, &attributes));
            children(node, colors, html);
            html.push_str(&format!("</{name}>"));
        }
        None => children(node, colors, html),
    }
}

fn children(node: &Value, colors: &[TextColor], html: &mut String) {
    for child in node.get("content").and_then(Value::as_array).into_iter().flatten() {
        self::node(child, colors, html);
    }
}

fn data_type(kind: &str) -> (String, String) {
    ("data-type".to_owned(), kind.to_owned())
}

/// A text node, inside the elements of its marks, the first outermost.
fn marked_text(node: &Value, colors: &[TextColor], html: &mut String) {
    let marks: Vec<(String, Vec<(String, String)>)> = node
        .get("marks")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|mark| {
            let attr = |name: &str| mark.get("attrs")?.get(name)?.as_str().map(str::to_owned);
            let simple = |name: &str| Some((name.to_owned(), Vec::new()));
            match mark.get("type")?.as_str()? {
                "bold" => simple("strong"),
                "italic" => simple("em"),
                "underline" => simple("u"),
                "strike" => simple("s"),
                "code" => simple("code"),
                "subscript" => simple("sub"),
                "superscript" => simple("sup"),
                "highlight" => simple("mark"),
                "small" => simple("small"),
                "link" => {
                    let mut attributes = vec![("href".to_owned(), attr("href")?)];
                    if let Some(target) = attr("target") {
                        attributes.push(("target".to_owned(), target));
                    }
                    Some(("a".to_owned(), attributes))
                }
                "textColor" => {
                    let name = attr("data-color")?;
                    let color = colors.iter().find(|color| color.name() == name)?;
                    Some((
                        "span".to_owned(),
                        vec![
                            ("data-color".to_owned(), name),
                            ("style".to_owned(), format!("color: {}", color.css())),
                        ],
                    ))
                }
                _ => None,
            }
        })
        .collect();
    for (name, attributes) in &marks {
        html.push_str(&opening_tag(name, attributes));
    }
    html.push_str(&escape(node.get("text").and_then(Value::as_str).unwrap_or_default()));
    for (name, _) in marks.iter().rev() {
        html.push_str(&format!("</{name}>"));
    }
}
