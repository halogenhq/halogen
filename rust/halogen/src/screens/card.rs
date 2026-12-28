//! A screen as a card in an AI client's chat, which reaches no server from there: each part's data is whole, and holds
//! what the user reads through a program.

use serde_json::Value;

use super::resolve::{key_text, list_query, own_query, page_size, refused, stats};
use super::{Faults, Figure, Resolved, bounds};
use crate::PanelUser;
use crate::ai::Operation;
use crate::ai::tools::Toolbox;
use crate::records::{CARD_ROWS, told_record};
use crate::schema::{self, Screen, ScreenPart, ScreenPartData, ScreenRecord, ScreenTable};

pub(crate) const PARTS: usize = 3;

/// A part of a card, with what the model reads of it.
pub(crate) struct CardPart {
    pub(crate) shown: Resolved,
    /// The rows of a table, by the member that holds them, or its record.
    pub(crate) told: Option<(&'static str, Value)>,
    /// The columns that a table was asked for and leaves out.
    pub(crate) not_drawn: Vec<String>,
    /// The page of the panel that shows the same.
    pub(crate) url: Option<String>,
}

pub(crate) async fn resolve<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    screen: &Screen,
) -> laravel::Result<(Vec<Option<CardPart>>, Faults)> {
    let mut faults = bounds::faults(screen);
    if screen.parts.len() > PARTS {
        faults.add("parts", format!("A card has at most {PARTS} parts."));
    }
    for (index, part) in screen.parts.iter().enumerate() {
        match part {
            ScreenPart::Table(table) if table.per_page.is_some_and(|asked| u64::from(asked) > CARD_ROWS.into()) => {
                faults.add(
                    format!("parts[{index}].per_page"),
                    format!("A card has at most {CARD_ROWS} records."),
                );
            }
            ScreenPart::Table(_) | ScreenPart::Stats(_) | ScreenPart::Record(_) => {}
            _ => faults.add(
                format!("parts[{index}].type"),
                "A part of a card is a table, stats or a record.",
            ),
        }
    }
    let mut parts = Vec::with_capacity(screen.parts.len());
    if !faults.is_empty() {
        return Ok((parts, faults));
    }
    for (index, part) in screen.parts.iter().enumerate() {
        let path = format!("parts[{index}]");
        parts.push(match part {
            ScreenPart::Table(part) => table(toolbox, part, &path, &mut faults).await?,
            ScreenPart::Record(part) => record(toolbox, part, &path, &mut faults).await?,
            ScreenPart::Stats(part) => stats(toolbox, part, &path, &mut faults).await?.map(|shown| CardPart {
                shown,
                told: None,
                not_drawn: Vec::new(),
                url: None,
            }),
            _ => None,
        });
    }
    Ok((parts, faults))
}

// A resource that says itself what a program reads of a record has no columns to draw.
fn represented(path: &str, reads: &str, faults: &mut Faults) {
    faults.add(
        format!("{path}.resource"),
        format!("No screen shows these records. Read them with {reads}."),
    );
}

async fn table<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    part: &ScreenTable,
    path: &str,
    faults: &mut Faults,
) -> laravel::Result<Option<CardPart>> {
    let parent = part.parent.as_ref().map(key_text);
    let is_nested = parent.is_some();
    let resource = match toolbox.reached(&part.resource, parent, Operation::List).await {
        Ok(resource) => resource,
        Err(refusal) => {
            faults.add(format!("{path}.resource"), refused(refusal)?);
            return Ok(None);
        }
    };
    let records = toolbox.records(&*resource);
    if records.is_represented() {
        represented(path, "list-records", faults);
        return Ok(None);
    }
    let size = part.per_page.map_or(CARD_ROWS, |asked| asked.max(1));
    let closed = toolbox.closed_choices(&*resource).await?;
    let table = match records.card_table(list_query(part), &part.columns, size, &closed).await {
        Ok(table) => table,
        Err(error) => {
            faults.refuse(path, error)?;
            return Ok(None);
        }
    };
    let url = (!is_nested && toolbox.shows_pages()).then(|| {
        let per_page = part.per_page.map(|asked| page_size(&table.schema, u64::from(asked)));
        let own = own_query(part, per_page);
        let list = toolbox.panel.url(&format!("/{}", table.data.resource.slug));
        if own.is_empty() { list } else { format!("{list}?{own}") }
    });
    let figures = table.count.map(|count| Figure {
        label: table.data.resource.plural_model_label.clone(),
        value: Value::from(count),
        format: None,
    });
    Ok(Some(CardPart {
        told: Some(("records", Value::Array(table.told()))),
        not_drawn: table.not_drawn,
        shown: Resolved::Data {
            data: ScreenPartData::Table(schema::ScreenTableData {
                table: Box::new(table.data),
            }),
            figures: figures.into_iter().collect(),
            list_url: url.clone(),
            component: None,
        },
        url,
    }))
}

async fn record<U: PanelUser>(
    toolbox: &Toolbox<'_, U>,
    part: &ScreenRecord,
    path: &str,
    faults: &mut Faults,
) -> laravel::Result<Option<CardPart>> {
    let parent = part.parent.as_ref().map(key_text);
    let resource = match toolbox.reached(&part.resource, parent, Operation::Read).await {
        Ok(resource) => resource,
        Err(refusal) => {
            faults.add(format!("{path}.resource"), refused(refusal)?);
            return Ok(None);
        }
    };
    let records = toolbox.records(&*resource);
    if records.is_represented() {
        represented(path, "get-record", faults);
        return Ok(None);
    }
    let key = key_text(&part.key);
    let closed = toolbox.closed_choices(&*resource).await?;
    let view = match records.card_record(&key, &closed).await {
        Ok(view) => view,
        Err(error) if matches!(error.status().as_u16(), 403 | 404) => {
            faults.add(format!("{path}.key"), "No such record, or none that you may read.");
            return Ok(None);
        }
        Err(error) => return Err(error),
    };
    let told = told_record(&view)?;
    Ok(Some(CardPart {
        url: toolbox.page(&*resource, &key).await?,
        told: Some(("record", told)),
        not_drawn: Vec::new(),
        shown: Resolved::Data {
            data: ScreenPartData::Record(schema::ScreenRecordData { record: Box::new(view) }),
            figures: Vec::new(),
            list_url: None,
            component: None,
        },
    }))
}
