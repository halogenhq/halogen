use crate::schema::{Screen, ScreenPart, ScreenPartKind, ScreenPartView, ScreenView};

use super::{Faults, Resolved};

/// The key of the words that a part shows in place of one that names something gone, or closed to
/// its viewer. What the part names stays with the model.
pub(crate) const UNAVAILABLE: &str = "screens.part.unavailable";

/// `screen` as its viewer sees it, each part with its data at `data_url` of its index, and a notice
/// that reads `unavailable` in place of a part with a fault.
pub(crate) fn view(
    screen: &Screen,
    parts: &[Option<Resolved>],
    faults: &Faults,
    unavailable: &str,
    data_url: impl Fn(usize) -> String,
) -> ScreenView {
    let parts = screen
        .parts
        .iter()
        .enumerate()
        .map(|(index, part)| {
            let (kind, heading, width) = described(part);
            let shown = parts.get(index).and_then(Option::as_ref);
            match shown {
                _ if faults.holds_part(&format!("parts[{index}]")) => ScreenPartView {
                    r#type: ScreenPartKind::Notice,
                    text: Some(unavailable.to_owned()),
                    width,
                    ..ScreenPartView::default()
                },
                Some(Resolved::Text(text)) => ScreenPartView {
                    r#type: ScreenPartKind::Text,
                    text: Some(text.clone()),
                    width,
                    ..ScreenPartView::default()
                },
                Some(Resolved::Data {
                    list_url, component, ..
                }) => ScreenPartView {
                    r#type: kind,
                    component: component.map(str::to_owned),
                    data_url: Some(data_url(index)),
                    heading,
                    list_url: list_url.clone(),
                    width,
                    ..ScreenPartView::default()
                },
                None => ScreenPartView {
                    r#type: ScreenPartKind::Notice,
                    text: Some(unavailable.to_owned()),
                    width,
                    ..ScreenPartView::default()
                },
            }
        })
        .collect();
    ScreenView {
        title: screen.title.clone(),
        parts,
        description: screen.description.clone(),
        url: None,
    }
}

fn described(part: &ScreenPart) -> (ScreenPartKind, Option<String>, Option<crate::schema::ScreenPartWidth>) {
    match part {
        ScreenPart::Table(table) => (ScreenPartKind::Table, table.heading.clone(), table.width),
        ScreenPart::Stats(stats) => (ScreenPartKind::Stats, stats.heading.clone(), stats.width),
        ScreenPart::Chart(chart) => (ScreenPartKind::Chart, chart.heading.clone(), chart.width),
        ScreenPart::Record(record) => (ScreenPartKind::Record, record.heading.clone(), record.width),
        ScreenPart::Widget(widget) => (ScreenPartKind::Widget, widget.heading.clone(), widget.width),
        ScreenPart::Text(text) => (ScreenPartKind::Text, None, text.width),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::schema::{ScreenPartData, ScreenStatsData};

    fn screen() -> Screen {
        serde_json::from_value(json!({
            "title": "Review desk",
            "parts": [
                { "type": "text", "text": "Where the desk stands." },
                { "type": "stats", "heading": "Waiting", "width": "half", "stats": [
                    { "label": "Waiting for a reviewer", "resource": "posts", "aggregate": "count" }
                ] },
                { "type": "chart", "heading": "Fees", "resource": "posts", "chart": "bar",
                  "aggregate": "sum", "column": "fee", "by": "stage" }
            ]
        }))
        .unwrap()
    }

    fn figures() -> Resolved {
        let data = ScreenPartData::Stats(ScreenStatsData::default());
        Resolved::Data {
            data,
            figures: Vec::new(),
            list_url: None,
            component: None,
        }
    }

    #[test]
    fn a_part_with_a_fault_shows_a_notice_and_the_others_their_data() {
        let screen = screen();
        let mut faults = Faults::default();
        faults.add(
            "parts[2].column",
            "These records have no column `fee` that you may read.",
        );
        let parts = [
            Some(Resolved::Text("Where the desk stands.".into())),
            Some(figures()),
            None,
        ];
        let view = view(
            &screen,
            &parts,
            &faults,
            "You don't have access to this part",
            |index| format!("/admin/screens/01/{index}"),
        );
        let kinds: Vec<_> = view.parts.iter().map(|part| part.r#type).collect();
        assert_eq!(
            kinds,
            [ScreenPartKind::Text, ScreenPartKind::Stats, ScreenPartKind::Notice]
        );
        assert_eq!(view.parts[1].data_url.as_deref(), Some("/admin/screens/01/1"));
        assert_eq!(view.parts[1].heading.as_deref(), Some("Waiting"));
        assert_eq!(view.parts[1].width, Some(crate::schema::ScreenPartWidth::Half));
        assert_eq!(
            view.parts[2].text.as_deref(),
            Some("You don't have access to this part")
        );
        assert_eq!(view.parts[2].heading, None);
        assert_eq!(view.parts[2].data_url, None);
    }
}
