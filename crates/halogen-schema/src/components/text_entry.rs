use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::EntryBase;

/// Read-only text under a label, which writes nothing. The record carries its value under its
/// `name`: an attribute of the record, or a state that the server computes from it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TextEntry {
    #[serde(flatten)]
    pub entry: EntryBase,
}

builtin!(TextEntry);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::entry;
    use crate::tests::round_trip;
    use crate::{Alignment, BuiltinComponent, Operation};

    #[test]
    fn round_trips() {
        let created = round_trip(BuiltinComponent::TextEntry(TextEntry {
            entry: EntryBase {
                hidden_on: vec![Operation::Create],
                placeholder: Some("Not saved yet".into()),
                tooltip: Some("When it was saved first".into()),
                alignment: Some(Alignment::End),
                inline_label: true,
                should_open_url_in_new_tab: true,
                ..entry("created_at")
            },
        }));
        assert_eq!(
            created,
            json!({
                "component": "TextEntry",
                "name": "created_at",
                "label": "Label",
                "inlineLabel": true,
                "hiddenOn": ["create"],
                "placeholder": "Not saved yet",
                "tooltip": "When it was saved first",
                "alignment": "end",
                "shouldOpenUrlInNewTab": true,
            })
        );
    }
}
