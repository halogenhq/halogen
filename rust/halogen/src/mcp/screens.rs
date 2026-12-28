use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use laravel::time::Timestamp;
use rmcp::model::{CallToolResult, MetaObject, Resource, ResourceContents, ToolAnnotations};
use serde::Serialize;
use serde_json::{Map, Value, json};

use super::server::answered;
use crate::PanelUser;
use crate::ai::tools::{Answer, Refusal, ToolError, Toolbox};
use crate::hash::content_hash;
use crate::i18n;
use crate::panel::AnyPanel;
use crate::records::CARD_ROWS;
use crate::renderer::SCREEN_WORDS;
use crate::schema::{McpScreen, McpScreenPanel, Screen, ScreenPartKind, ScreenPartView};
use crate::screens::{Figure, Resolved, card, show, view};

pub(super) const EXTENSION: &str = "io.modelcontextprotocol/ui";
pub(super) const DOCUMENT_TYPE: &str = "text/html;profile=mcp-app";

const ROOT: &str = "ui://halogen/screen/";
const META: &str = "halogenhq.dev/screen";

// Claude gives a card no result past about 150,000 characters.
const LONGEST_CARD: usize = 140_000;

const DESCRIPTION: &str = "Shows the user a card in the chat with up to three parts: a table of records, figures or a \
    record. Read what you need with the other tools first, then call this once, for the answer that is worth looking \
    at. A part carries a query, never data: a `resource` with what its list takes, as describe-resources gives it. A \
    table takes `per_page` up to 10 and the `columns` to show. A figure is an `aggregate` over a `column`, which \
    `count` needs none of, and one with a `date` column covers its last `days`. A record takes its `key`. The card \
    shows the values, so say what they mean rather than list them again. A fault names its path, such as \
    `parts[1].date`: correct that part and call this again.";

/// The HTML that an AI client draws a panel's screens with: the renderer's, with the words of a locale, the colors that
/// the panel registers and nobody's data, since a client may keep it for all its users.
pub(super) struct ScreenDocument {
    html: String,
    build: String,
    /// It has the build in it, since clients keep a document by its address.
    uri: String,
}

/// Those that the panel built, by locale.
#[derive(Default)]
pub(crate) struct ScreenDocuments(Mutex<BTreeMap<String, Arc<ScreenDocument>>>);

impl fmt::Debug for ScreenDocuments {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("ScreenDocuments").finish_non_exhaustive()
    }
}

impl ScreenDocument {
    /// The one of `locale`, for a panel that shows screens to a client that draws them.
    fn of<U>(panel: &AnyPanel<U>, locale: &str) -> laravel::Result<Option<Arc<Self>>> {
        let Some(html) = source(panel) else {
            return Ok(None);
        };
        let documents = || {
            let held = panel.ai.screen_documents.0.lock();
            held.unwrap_or_else(PoisonError::into_inner)
        };
        if let Some(built) = documents().get(locale) {
            return Ok(Some(Arc::clone(built)));
        }
        let messages = panel.localization.translator.messages(locale);
        let colors = panel.branding.registered_css().unwrap_or_default();
        let build = content_hash(format!("{html}{colors}{}", serde_json::to_string(&messages)?));
        let words = json!({ "v": build, "locale": locale, "messages": messages }).to_string();
        let mut head = format!(
            r#"<script type="application/json">{}</script>"#,
            words.replace('<', "\\u003c")
        );
        if !colors.is_empty() {
            head.push_str(&format!("<style>{colors}</style>"));
        }
        let document = Arc::new(Self {
            html: html.replacen(SCREEN_WORDS, &head, 1),
            uri: format!("{ROOT}{build}/{locale}"),
            build,
        });
        documents().insert(locale.to_owned(), Arc::clone(&document));
        Ok(Some(document))
    }

    pub(super) fn current<U>(panel: &AnyPanel<U>) -> laravel::Result<Option<Arc<Self>>> {
        Self::of(panel, &i18n::locale())
    }

    /// The one that `uri` names, in its locale. One of an earlier build is gone, so its address gives today's.
    pub(super) fn at<U>(panel: &AnyPanel<U>, uri: &str) -> laravel::Result<Option<Arc<Self>>> {
        if !uri.starts_with(ROOT) {
            return Ok(None);
        }
        let named = uri.rsplit('/').next().unwrap_or_default();
        match panel.localization.translator.offered_locale(named) {
            Some(locale) => Self::of(panel, locale),
            None => Self::current(panel),
        }
    }

    pub(super) fn listed(&self) -> Resource {
        Resource::new(&self.uri, "screen")
            .with_title("Screen")
            .with_description("Draws the card that show-screen answers.")
            .with_mime_type(DOCUMENT_TYPE)
    }

    pub(super) fn contents(&self, uri: String) -> ResourceContents {
        ResourceContents::text(&self.html, uri)
            .with_mime_type(DOCUMENT_TYPE)
            .with_meta(meta("ui", json!({ "prefersBorder": true })))
    }
}

fn source<U>(panel: &AnyPanel<U>) -> Option<&'static str> {
    let shows = panel.ai.mcp.as_ref().is_some_and(|mcp| !mcp.without_screens);
    panel.renderer.as_ref().filter(|_| shows)?.screen
}

pub(super) fn is_shown<U>(panel: &AnyPanel<U>) -> bool {
    source(panel).is_some()
}

fn meta(name: &str, value: Value) -> MetaObject {
    MetaObject(Map::from_iter([(name.to_owned(), value)]))
}

/// The tool, for a caller that reads the records of a resource.
pub(super) async fn tool<U: PanelUser>(toolbox: &Toolbox<'_, U>) -> laravel::Result<Option<rmcp::model::Tool>> {
    let slugs = toolbox.readable().await?;
    let Some(document) = ScreenDocument::current(toolbox.panel)?.filter(|_| !slugs.is_empty()) else {
        return Ok(None);
    };
    let Value::Object(input) = parameters(&slugs) else {
        return Ok(None);
    };
    let hints = ToolAnnotations::new()
        .read_only(true)
        .idempotent(true)
        .open_world(false);
    Ok(Some(
        rmcp::model::Tool::new(show::NAME, DESCRIPTION, Arc::new(input))
            .with_title("Show a screen")
            .with_annotations(hints)
            .with_meta(meta("ui", json!({ "resourceUri": document.uri }))),
    ))
}

// A part of what the assistant's tool takes.
fn parameters(slugs: &[&str]) -> Value {
    let mut input = show::parameters(&[]);
    let parts = &mut input["properties"]["parts"];
    parts["maxItems"] = card::PARTS.into();
    let part = &mut parts["items"]["properties"];
    if let Some(part) = part.as_object_mut() {
        for name in [
            "width",
            "chart",
            "aggregate",
            "column",
            "date",
            "interval",
            "last",
            "by",
            "text",
        ] {
            part.shift_remove(name);
        }
    }
    let resource = json!({ "type": "string", "enum": slugs });
    part["type"] = json!({ "enum": ["table", "stats", "record"] });
    part["per_page"] = json!({ "type": "integer", "minimum": 1, "maximum": CARD_ROWS });
    part["stats"]["items"]["properties"]["resource"] = resource.clone();
    part["resource"] = resource;
    input
}

// What the model reads of a card.
#[derive(Serialize)]
struct CardAnswer {
    title: String,
    parts: Vec<ToldPart>,
}

#[derive(Default, Serialize)]
struct ToldPart {
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    r#type: Option<ScreenPartKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    figures: Vec<Figure>,
    #[serde(rename = "notDrawn", skip_serializing_if = "Vec::is_empty")]
    not_drawn: Vec<String>,
    #[serde(flatten)]
    told: Map<String, Value>,
}

pub(super) async fn call<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    arguments: Map<String, Value>,
) -> Result<CallToolResult, Refusal> {
    let screen: Screen = serde_json::from_value(Value::Object(arguments))
        .map_err(|error| ToolError::new("invalid", format!("The screen isn't valid: {error}.")))?;
    let (parts, faults) = card::resolve(toolbox, &screen).await?;
    if !faults.is_empty() {
        return Err(show::refused(&faults));
    }
    let panel = toolbox.panel;
    let url = panel.url("").trim_end_matches('/').to_owned();
    let page = parts.iter().flatten().find_map(|part| part.url.clone());
    let mut answer = CardAnswer {
        title: screen.title.clone(),
        parts: Vec::with_capacity(parts.len()),
    };
    let mut resolved = Vec::with_capacity(parts.len());
    for (index, part) in parts.into_iter().enumerate() {
        let told = part.as_ref().and_then(|part| part.told.clone());
        let not_drawn = part.as_ref().map(|part| part.not_drawn.clone());
        let shown = part.map(|part| part.shown);
        answer.parts.push(ToldPart {
            path: format!("parts[{index}]"),
            figures: match &shown {
                Some(Resolved::Data { figures, .. }) => figures.clone(),
                _ => Vec::new(),
            },
            not_drawn: not_drawn.unwrap_or_default(),
            told: told.into_iter().map(|(name, value)| (name.to_owned(), value)).collect(),
            ..ToldPart::default()
        });
        resolved.push(shown);
    }
    let mut shown = view(&screen, &resolved, &faults, "", |index| index.to_string());
    shown.url = Some(page.unwrap_or_else(|| url.clone()));
    for (told, part) in answer.parts.iter_mut().zip(&shown.parts) {
        told.r#type = Some(part.r#type);
    }
    let data = resolved
        .into_iter()
        .enumerate()
        .filter_map(|(index, part)| match part {
            Some(Resolved::Data { data, .. }) => Some((index.to_string(), data)),
            _ => None,
        })
        .collect();
    let card = McpScreen {
        v: ScreenDocument::current(panel)?
            .map(|document| document.build.clone())
            .unwrap_or_default(),
        read_at: Timestamp::now().strftime("%Y-%m-%dT%H:%M:%SZ").to_string(),
        panel: McpScreenPanel {
            brand_name: panel.brand().to_owned(),
            url,
            locale: i18n::locale(),
            formatting_locale: i18n::formatting_locale(),
            timezone: i18n::timezone_name(),
        },
        screen: shown,
        data,
    };
    fitted(card, answer, &panel.trans("screens.part.too_large", &[]))
}

fn json_of(value: &impl Serialize) -> Result<Value, Refusal> {
    serde_json::to_value(value).map_err(|error| Refusal::Internal(error.into()))
}

// The answer without the parts that would make it too long, the last ones first.
fn fitted(mut card: McpScreen, mut answer: CardAnswer, notice: &str) -> Result<CallToolResult, Refusal> {
    let mut left = answer.parts.len();
    loop {
        let mut result = answered(&Answer {
            about: "what the card shows".to_owned(),
            value: json_of(&answer)?,
        });
        result.meta = Some(meta(META, json_of(&card)?));
        let length = json_of(&result)?.to_string().chars().count();
        if length <= LONGEST_CARD || left == 0 {
            return Ok(result);
        }
        left -= 1;
        card.data.remove(&left.to_string());
        card.screen.parts[left] = ScreenPartView {
            r#type: ScreenPartKind::Notice,
            text: Some(notice.to_owned()),
            ..ScreenPartView::default()
        };
        answer.parts[left] = ToldPart {
            path: format!("parts[{left}]"),
            error: Some("Too large for a card: ask for fewer columns or records."),
            ..ToldPart::default()
        };
    }
}
