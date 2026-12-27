pub(crate) mod store;

pub use self::store::PlacedWidget;
use crate::schema::{self, DashboardLayout, Responsive};

// Every declared widget, the shown ones in the user's order. The application changes its widgets after a layout was
// stored: one that it adds comes in its declared place, hidden when it is hidden by default.
fn arranged(declared: &[PlacedWidget], stored: &[PlacedWidget]) -> Vec<PlacedWidget> {
    let mut placed = known(declared, stored);
    for (index, widget) in declared.iter().enumerate() {
        if named(&placed, &widget.name).is_none() {
            place(&mut placed, widget.clone(), &declared[..index]);
        }
    }
    placed
}

// What a write stores. A widget that the user may not see is in none of the page's lists, and keeps its place.
pub(crate) fn kept(
    declared: &[PlacedWidget],
    denied: &[&str],
    stored: &[PlacedWidget],
    sent: &[PlacedWidget],
) -> Vec<PlacedWidget> {
    let stored = known(declared, stored);
    let mut placed: Vec<PlacedWidget> = known(declared, sent)
        .into_iter()
        .filter(|widget| !denied.contains(&widget.name.as_str()))
        .map(|widget| PlacedWidget {
            column_span: widget
                .column_span
                .or_else(|| named(&stored, &widget.name).and_then(|before| before.column_span)),
            ..widget
        })
        .collect();
    for (index, widget) in stored.iter().enumerate() {
        if denied.contains(&widget.name.as_str()) {
            place(&mut placed, widget.clone(), &stored[..index]);
        }
    }
    placed
}

fn known(declared: &[PlacedWidget], widgets: &[PlacedWidget]) -> Vec<PlacedWidget> {
    widgets
        .iter()
        .filter(|widget| named(declared, &widget.name).is_some())
        .cloned()
        .collect()
}

// A shown widget goes after the last of those before it that shows, or first.
fn place(placed: &mut Vec<PlacedWidget>, widget: PlacedWidget, before: &[PlacedWidget]) {
    if widget.hidden {
        placed.push(widget);
        return;
    }
    let after = before
        .iter()
        .rev()
        .find_map(|one| placed.iter().position(|other| other.name == one.name && !other.hidden));
    placed.insert(after.map_or(0, |index| index + 1), widget);
}

fn named<'a>(widgets: &'a [PlacedWidget], name: &str) -> Option<&'a PlacedWidget> {
    widgets.iter().find(|widget| widget.name == name)
}

// Splits `widgets`, those that the user may see as declared, into the ones that the page shows and the ones that it
// offers. `stored` is none for a user without a layout.
pub(crate) fn arrange(
    declared: &[PlacedWidget],
    stored: Option<&[PlacedWidget]>,
    widgets: &[schema::Widget],
    url: String,
) -> (Vec<schema::Widget>, DashboardLayout) {
    let own = stored.unwrap_or_default();
    let sized = |widget: &schema::Widget| {
        let mut widget = widget.clone();
        if let Some(span) = named(own, &widget.name).and_then(|placed| placed.column_span) {
            widget.column_span = Responsive::all(span);
        }
        widget
    };
    let placed = arranged(declared, own);
    let shown = placed
        .iter()
        .filter(|one| !one.hidden)
        .filter_map(|one| widgets.iter().find(|widget| widget.name == one.name))
        .map(sized)
        .collect();
    let hidden = widgets
        .iter()
        .filter(|widget| named(&placed, &widget.name).is_some_and(|one| one.hidden))
        .map(sized)
        .collect();
    let layout = DashboardLayout {
        hidden,
        is_customized: stored.is_some(),
        url,
    };
    (shown, layout)
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;
    use crate::schema::ColumnSpan;

    #[derive(Deserialize)]
    struct Vectors {
        arranged: Vec<Arranged>,
        written: Vec<Written>,
    }

    #[derive(Deserialize)]
    struct Arranged {
        case: String,
        declared: Vec<Declared>,
        #[serde(default)]
        denied: Vec<String>,
        stored: Vec<PlacedWidget>,
        shown: Vec<Shown>,
        hidden: Vec<String>,
    }

    #[derive(Deserialize)]
    struct Written {
        case: String,
        declared: Vec<Declared>,
        #[serde(default)]
        denied: Vec<String>,
        stored: Vec<PlacedWidget>,
        sent: schema::DashboardLayoutWrite,
        kept: Vec<PlacedWidget>,
    }

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Declared {
        Name(String),
        #[serde(rename_all = "camelCase")]
        HiddenByDefault {
            name: String,
            hidden_by_default: bool,
        },
    }

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Shown {
        Name(String),
        #[serde(rename_all = "camelCase")]
        Sized {
            name: String,
            column_span: ColumnSpan,
        },
    }

    fn vectors() -> Vectors {
        serde_json::from_str(include_str!("../../../../conformance/vectors/dashboard-layouts.json")).unwrap()
    }

    fn declaration(declared: Vec<Declared>) -> Vec<PlacedWidget> {
        declared
            .into_iter()
            .map(|widget| match widget {
                Declared::Name(name) => PlacedWidget::new(name),
                Declared::HiddenByDefault {
                    name,
                    hidden_by_default,
                } => PlacedWidget {
                    hidden: hidden_by_default,
                    ..PlacedWidget::new(name)
                },
            })
            .collect()
    }

    #[test]
    fn a_layout_arranges_the_widgets_as_the_vectors_say() {
        for Arranged {
            case,
            declared,
            denied,
            stored,
            shown,
            hidden,
        } in vectors().arranged
        {
            let declared = declaration(declared);
            let widgets: Vec<schema::Widget> = declared
                .iter()
                .filter(|widget| !denied.contains(&widget.name))
                .map(|widget| schema::Widget {
                    name: widget.name.clone(),
                    ..schema::Widget::default()
                })
                .collect();
            let (page, layout) = arrange(&declared, Some(&stored), &widgets, "/admin/layout".to_owned());
            let page: Vec<_> = page
                .into_iter()
                .map(|widget| (widget.name, widget.column_span))
                .collect();
            let expected: Vec<_> = shown
                .into_iter()
                .map(|widget| match widget {
                    Shown::Name(name) => (name, Responsive::default()),
                    Shown::Sized { name, column_span } => (name, Responsive::all(column_span)),
                })
                .collect();
            assert_eq!(page, expected, "{case}");
            let offered: Vec<String> = layout.hidden.into_iter().map(|widget| widget.name).collect();
            assert_eq!(offered, hidden, "{case}");
        }
    }

    #[test]
    fn a_write_stores_what_the_vectors_say() {
        for Written {
            case,
            declared,
            denied,
            stored,
            sent,
            kept: expected,
        } in vectors().written
        {
            let sent: Vec<PlacedWidget> = sent
                .widgets
                .into_iter()
                .map(|widget| PlacedWidget {
                    column_span: widget.column_span,
                    ..PlacedWidget::new(widget.name)
                })
                .chain(sent.hidden.into_iter().map(|name| PlacedWidget {
                    hidden: true,
                    ..PlacedWidget::new(name)
                }))
                .collect();
            let denied: Vec<&str> = denied.iter().map(String::as_str).collect();
            assert_eq!(
                kept(&declaration(declared), &denied, &stored, &sent),
                expected,
                "{case}"
            );
        }
    }

    #[test]
    fn a_user_without_a_layout_sees_the_declaration() {
        let declared = [
            PlacedWidget::new("revenue"),
            PlacedWidget {
                hidden: true,
                ..PlacedWidget::new("fees")
            },
        ];
        let widgets = ["revenue", "fees"].map(|name| schema::Widget {
            name: name.to_owned(),
            ..schema::Widget::default()
        });
        let (shown, layout) = arrange(&declared, None, &widgets, "/admin/layout".to_owned());
        assert_eq!(shown, widgets[..1]);
        assert_eq!(layout.hidden, widgets[1..]);
        assert!(!layout.is_customized);
    }
}
