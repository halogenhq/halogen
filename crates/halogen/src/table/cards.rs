//! The places that a table's columns take on a record's card, which shows the record where the
//! table's container is too narrow for its rows.

use serde_json::Value;

use crate::schema::{CardRole, Column};

/// How many columns the card shows at its foot unless the table places them.
const DEFAULT_META: usize = 2;

/// Gives `columns` their default places on the card, unless one of them takes a place itself: the
/// column `title`, or else the first text column that isn't a badge, as the card's title; the first
/// badge column as its badge; and the two columns that show at first after the title, other than
/// images, as its meta. The others stay off the card, and the record's page shows them.
pub(crate) fn default_places(columns: &mut [Column], title: Option<&str>) {
    if columns.iter().any(|column| column.card.is_some()) {
        return;
    }
    let is_badge = |column: &Column| column.props.get("badge") == Some(&Value::Bool(true));
    let titled = title
        .and_then(|title| columns.iter().position(|column| column.name == title))
        .or_else(|| {
            columns
                .iter()
                .position(|column| column.component == "TextColumn" && !is_badge(column))
        });
    if let Some(index) = titled {
        columns[index].card = Some(CardRole::Title);
    }
    if let Some(badge) = columns
        .iter_mut()
        .find(|column| column.card.is_none() && is_badge(column))
    {
        badge.card = Some(CardRole::Badge);
    }
    // The columns that follow the title say most about it; a key or a date before it, the least.
    let after = titled.map_or(0, |index| index + 1);
    let metas: Vec<usize> = (after..columns.len())
        .chain(0..after)
        .filter(|&index| {
            let column = &columns[index];
            column.card.is_none() && !column.toggled_hidden_by_default && column.component != "ImageColumn"
        })
        .take(DEFAULT_META)
        .collect();
    for index in metas {
        columns[index].card = Some(CardRole::Meta);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn column(name: &str, component: &str, props: Value) -> Column {
        Column {
            component: component.into(),
            name: name.into(),
            label: name.into(),
            props: props.as_object().cloned().unwrap_or_default(),
            ..Column::default()
        }
    }

    fn places(columns: &[Column]) -> Vec<(&str, Option<CardRole>)> {
        columns
            .iter()
            .map(|column| (column.name.as_str(), column.card))
            .collect()
    }

    fn posts() -> Vec<Column> {
        vec![
            column("id", "TextColumn", json!({})),
            column("title", "TextColumn", json!({})),
            column("stage", "TextColumn", json!({ "badge": true })),
            column("cover", "ImageColumn", json!({})),
            column("published_at", "TextColumn", json!({})),
            column("views", "TextColumn", json!({})),
        ]
    }

    #[test]
    fn the_record_title_heads_the_card_with_its_first_badge_and_the_two_facts_after_it() {
        let mut columns = posts();
        default_places(&mut columns, Some("title"));
        assert_eq!(
            places(&columns),
            [
                ("id", None),
                ("title", Some(CardRole::Title)),
                ("stage", Some(CardRole::Badge)),
                ("cover", None),
                ("published_at", Some(CardRole::Meta)),
                ("views", Some(CardRole::Meta)),
            ]
        );
        let mut last = vec![
            column("id", "TextColumn", json!({})),
            column("views", "TextColumn", json!({})),
            column("title", "TextColumn", json!({})),
        ];
        default_places(&mut last, Some("title"));
        assert_eq!(
            places(&last),
            [
                ("id", Some(CardRole::Meta)),
                ("views", Some(CardRole::Meta)),
                ("title", Some(CardRole::Title))
            ]
        );
    }

    #[test]
    fn without_a_title_column_the_first_text_column_that_isnt_a_badge_heads_it() {
        let mut columns = vec![
            column("avatar", "ImageColumn", json!({})),
            column("role", "TextColumn", json!({ "badge": true })),
            column("name", "TextColumn", json!({})),
        ];
        default_places(&mut columns, Some("missing"));
        assert_eq!(
            places(&columns),
            [
                ("avatar", None),
                ("role", Some(CardRole::Badge)),
                ("name", Some(CardRole::Title))
            ]
        );
    }

    #[test]
    fn a_column_hidden_at_first_stays_off_the_card() {
        let mut columns = posts();
        columns[4].toggled_hidden_by_default = true;
        default_places(&mut columns, Some("title"));
        assert_eq!(columns[4].card, None);
        assert_eq!(columns[5].card, Some(CardRole::Meta));
        assert_eq!(columns[0].card, Some(CardRole::Meta));
    }

    #[test]
    fn a_table_that_places_one_column_places_every_column_itself() {
        let mut columns = posts();
        columns[4].card = Some(CardRole::Description);
        default_places(&mut columns, Some("title"));
        assert_eq!(
            places(&columns)
                .into_iter()
                .filter(|(_, card)| card.is_some())
                .collect::<Vec<_>>(),
            [("published_at", Some(CardRole::Description))]
        );
    }
}
