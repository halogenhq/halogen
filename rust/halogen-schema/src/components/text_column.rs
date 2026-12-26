use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{CodeKind, ColumnBase, PhoneFormat, ValueColor, ValueIcon, ValueLabel, is_false, present};
use crate::{Color, Icon};

/// A column that shows its value as text, or as a badge, a number in the viewer's locale and a
/// timestamp as a date. A list shows its items, separated by commas or one per line.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextColumn {
    /// The props every column has.
    #[serde(flatten)]
    pub column: ColumnBase,
    /// How many characters show before the text is cut, with the whole text on hover.
    pub limit: Option<u32>,
    /// Whether the initials of the person that the value names show before it, in a tone that the name picks.
    #[serde(default, skip_serializing_if = "is_false")]
    pub avatar: bool,
    /// Whether a button copies the value to the clipboard.
    #[serde(default, skip_serializing_if = "is_false")]
    pub copyable: bool,
    /// Whether the value shows as a badge.
    #[serde(default, skip_serializing_if = "is_false")]
    pub badge: bool,
    /// The color of the values that `colors` doesn't name. A badge without one is gray.
    pub color: Option<Color>,
    /// The colors of the cells by their value, which win over `color`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<ValueColor>,
    /// Shows a timestamp or a date in the viewer's locale and time zone.
    pub format: Option<DateFormat>,
    /// Shows a number in the viewer's locale, or an amount of money in a currency.
    pub numeric: Option<NumberFormat>,
    /// Shows the name of the code that the value holds, such as "Vietnam" for `VN`.
    pub name_of: Option<CodeKind>,
    /// Shows a phone number that the value holds in E.164 in this format, with a link that calls it.
    pub phone: Option<PhoneFormat>,
    /// Text before the value, such as a currency sign.
    pub prefix: Option<String>,
    /// Text after the value, such as a unit.
    pub suffix: Option<String>,
    /// The text shown for each value, in place of the value.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<ValueLabel>,
    /// The text shown, muted, for a missing value.
    pub placeholder: Option<String>,
    /// The value shown for a missing value, formatted as any other, which may be `null`.
    #[serde(default, deserialize_with = "present")]
    pub default: Option<Value>,
    /// The record's attribute shown, smaller, below the value.
    pub description: Option<String>,
    /// An icon before the value.
    pub icon: Option<Icon>,
    /// The icons of the values, which win over `icon`: in the value's badge, or before a single value shown as text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub icons: Vec<ValueIcon>,
    /// Whether long text wraps onto more lines, rather than staying on one.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap: bool,
    /// How many lines wrapped text shows before it is cut.
    pub line_clamp: Option<u8>,
    /// Whether a list shows one item per line, rather than separated by commas.
    #[serde(default, skip_serializing_if = "is_false")]
    pub list: bool,
    /// How many items of a list show, followed by how many more there are.
    pub limit_list: Option<u32>,
    /// Text shown on hover or focus of a cell.
    pub tooltip: Option<String>,
    /// Whether the value is HTML that the server rendered from Markdown or sanitized, which the cell
    /// shows as rich content.
    #[serde(default, skip_serializing_if = "is_false")]
    pub html: bool,
    /// How many words show before the text is cut, with the whole text on hover.
    pub words: Option<u32>,
    /// The size of the text. It defaults to small, the table's own.
    pub size: Option<TextSize>,
    /// The weight of the text. It defaults to normal.
    pub weight: Option<FontWeight>,
    /// The font of the text. It defaults to the panel's sans-serif.
    pub font_family: Option<FontFamily>,
    /// How long the date of a `format` is written, medium without one, as in "Mar 4, 2026".
    pub date_style: Option<DateStyle>,
    /// How long the time of a `format` is written, short without one, as in "2:30 PM".
    pub time_style: Option<DateStyle>,
    /// The moment shown on hover or focus of a timestamp, in this format.
    pub date_tooltip: Option<DateFormat>,
    /// The IANA time zone that a timestamp shows in, rather than the panel's.
    pub timezone: Option<String>,
    /// Whether a list shows one item per line, each after a bullet.
    #[serde(default, skip_serializing_if = "is_false")]
    pub bulleted: bool,
    /// Whether a list that `limitList` cuts offers to show its other items, and to hide them again.
    #[serde(default, skip_serializing_if = "is_false")]
    pub expandable_limited_list: bool,
    /// The text that splits a text value into the items of a list, as in `","`.
    pub separator: Option<String>,
    /// The name of the record action that a click on the cell runs, when the record offers it.
    pub action: Option<String>,
    /// Whether a click on the cell does nothing, rather than what a click on its row does.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_click: bool,
    /// Whether the URL that a row carries for the cell opens in a new tab.
    #[serde(default, skip_serializing_if = "is_false")]
    pub open_url_in_new_tab: bool,
    /// The summaries of the column that the table's footer and its group rows show, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub summarizers: Vec<Summarizer>,
    /// Whether the value is one that the server computes apart from the record, which the cell shows a
    /// placeholder for until the page's `lazyStates` holds it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub lazy: bool,
}

builtin_column!(TextColumn);

/// A summary of a [`TextColumn`]'s or an [`IconColumn`](super::IconColumn)'s values, whose value a
/// list's summaries carry under its `kind`, for the page, for all the matching records and for each
/// group.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summarizer {
    /// What the summary computes, which also names its value.
    pub kind: SummaryKind,
    /// Whether a `count` of an `IconColumn` counts the records of each value that the column draws
    /// an icon for, which the summary's `icons` carries.
    #[serde(default, skip_serializing_if = "is_false")]
    pub icons: bool,
    /// What the summary's value is headed by, rather than the kind's own word. A `custom` summary
    /// always has one.
    pub label: Option<String>,
    /// The BCP 47 locale that writes the summary's value, as in `"vi-VN"`, rather than the column's
    /// or the panel's.
    pub locale: Option<String>,
    /// The name of a `custom` summary, under which a list's summaries carry its value in `custom`.
    pub name: Option<String>,
    /// Whether a `custom` summary's value is text, which shows as it is, rather than a number or a
    /// moment, which shows as the column writes its values.
    #[serde(default, skip_serializing_if = "is_false")]
    pub plain: bool,
}

/// What a [`Summarizer`] computes over the values of its column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SummaryKind {
    /// The sum of the values.
    Sum,
    /// The average of the values that aren't empty.
    Average,
    /// How many records have a value.
    Count,
    /// The smallest and the largest value.
    Range,
    /// A typed aggregate of the records that the host declares, which its `name` tells apart.
    Custom,
}

impl SummaryKind {
    /// The kind's name, under which a list's summaries carry its value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sum => "sum",
            Self::Average => "average",
            Self::Count => "count",
            Self::Range => "range",
            Self::Custom => "custom",
        }
    }
}

/// The size of a [`TextColumn`]'s text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextSize {
    /// Extra small, as a caption.
    #[serde(rename = "xs")]
    ExtraSmall,
    /// Small, the table's own.
    #[serde(rename = "sm")]
    Small,
    /// Medium, as body text.
    #[serde(rename = "md")]
    Medium,
    /// Large, as a heading.
    #[serde(rename = "lg")]
    Large,
}

/// The weight of a [`TextColumn`]'s text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FontWeight {
    /// 100.
    Thin,
    /// 200.
    ExtraLight,
    /// 300.
    Light,
    /// 400, the default.
    Normal,
    /// 500.
    Medium,
    /// 600.
    SemiBold,
    /// 700.
    Bold,
    /// 800.
    ExtraBold,
    /// 900.
    Black,
}

/// The font of a [`TextColumn`]'s text, one of the panel's three.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FontFamily {
    /// The panel's sans-serif, the default.
    Sans,
    /// The panel's serif.
    Serif,
    /// The panel's monospace, as for codes and paths.
    Mono,
}

/// How long a date or a time is written in the viewer's locale, as the `dateStyle` and `timeStyle`
/// of the browser's `Intl.DateTimeFormat` write it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DateStyle {
    /// As in "3/4/26" and "2:30 PM".
    Short,
    /// As in "Mar 4, 2026" and "2:30:00 PM".
    Medium,
    /// As in "March 4, 2026" and "2:30:00 PM GMT+7".
    Long,
    /// As in "Wednesday, March 4, 2026" and "2:30:00 PM Indochina Time".
    Full,
}

/// How a [`TextColumn`] or a text entry shows a timestamp, a date or a time of day.
///
/// No variant is named `Date`, `DateTime` or `Time`: compiler errors would then spell the host's
/// `civil::Date` and Halogen's `DateTime` bound by their full paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DateFormat {
    /// The date without the time, as in "Mar 4, 2026".
    #[serde(rename = "date")]
    DateOnly,
    /// The date and the time, as in "Mar 4, 2026, 2:30 PM".
    #[serde(rename = "dateTime")]
    DateAndTime,
    /// The time without the date, as in "2:30 PM": a timestamp's in the viewer's time zone, and a
    /// time of day, as "18:30:00", as it is.
    #[serde(rename = "time")]
    TimeOnly,
    /// How long ago the moment was, or how far ahead it is, as in "3 days ago". More than 30 days
    /// away, it is the day, as in "Mar 4", with its year when it isn't this one.
    #[serde(rename = "since")]
    Since,
}

/// How a [`TextColumn`] shows a number, with the browser's `Intl.NumberFormat`.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NumberFormat {
    /// How many digits follow the decimal separator. It defaults to the locale's, or to the
    /// currency's for money.
    pub decimal_places: Option<u8>,
    /// The ISO 4217 code of the currency of an amount of money, as in `"EUR"`.
    pub currency: Option<String>,
    /// What the value is divided by before it shows, as `100` for an amount stored in cents.
    pub divide_by: Option<u32>,
    /// The BCP 47 locale that writes the number, as in `"vi-VN"`, rather than the panel's.
    pub locale: Option<String>,
    /// Whether the number shows in its short form, as in "1.2K" or "₫12M".
    #[serde(default, skip_serializing_if = "is_false")]
    pub compact: bool,
    /// Whether the value counts the minor unit of its currency, as an amount stored in cents, which
    /// ISO 4217 gives each currency. It takes no `divide_by`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub minor_units: bool,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::components::column::column;
    use crate::tests::round_trip;
    use crate::{BuiltinColumn, Column};

    #[test]
    fn round_trips_and_converts_into_an_open_column() {
        let status = round_trip(BuiltinColumn::TextColumn(TextColumn {
            column: column("status"),
            badge: true,
            color: Some(Color::Gray),
            colors: vec![ValueColor {
                value: json!("published"),
                color: Color::Success,
            }],
            icons: vec![ValueIcon {
                value: json!("published"),
                icon: Icon::Globe,
            }],
            ..TextColumn::default()
        }));
        assert_eq!(status["component"], json!("TextColumn"));
        assert_eq!(status["badge"], json!(true));
        assert_eq!(status["color"], json!("gray"));
        assert_eq!(status["colors"], json!([{ "value": "published", "color": "success" }]));
        assert_eq!(status["icons"], json!([{ "value": "published", "icon": "globe" }]));
        for absent in [
            "limit", "copyable", "format", "numeric", "labels", "default", "list", "tooltip",
        ] {
            assert!(status.get(absent).is_none(), "{absent}");
        }

        let created_at = Column::from(TextColumn {
            column: column("created_at"),
            format: Some(DateFormat::DateAndTime),
            ..TextColumn::default()
        });
        assert_eq!(created_at.component, "TextColumn");
        assert_eq!(created_at.name, "created_at");
        assert_eq!(
            created_at.props,
            json!({ "format": "dateTime" }).as_object().unwrap().clone()
        );
    }

    #[test]
    fn formats_round_trip() {
        let price = round_trip(BuiltinColumn::TextColumn(TextColumn {
            column: column("price"),
            numeric: Some(NumberFormat {
                decimal_places: Some(2),
                currency: Some("EUR".into()),
                ..NumberFormat::default()
            }),
            labels: vec![ValueLabel {
                value: json!(0),
                label: "Free".into(),
            }],
            default: Some(json!(0)),
            line_clamp: Some(2),
            limit_list: Some(3),
            ..TextColumn::default()
        }));
        assert_eq!(price["numeric"], json!({ "decimalPlaces": 2, "currency": "EUR" }));
        assert_eq!(price["labels"], json!([{ "value": 0, "label": "Free" }]));
        assert_eq!((&price["default"], &price["lineClamp"]), (&json!(0), &json!(2)));
        assert_eq!(price["limitList"], json!(3));
    }

    #[test]
    fn presentation_round_trips() {
        let excerpt = round_trip(BuiltinColumn::TextColumn(TextColumn {
            column: column("excerpt"),
            html: true,
            words: Some(12),
            size: Some(TextSize::ExtraSmall),
            weight: Some(FontWeight::SemiBold),
            font_family: Some(FontFamily::Mono),
            date_style: Some(DateStyle::Long),
            time_style: Some(DateStyle::Short),
            date_tooltip: Some(DateFormat::Since),
            timezone: Some("Asia/Ho_Chi_Minh".into()),
            bulleted: true,
            expandable_limited_list: true,
            separator: Some(",".into()),
            numeric: Some(NumberFormat {
                divide_by: Some(100),
                locale: Some("vi-VN".into()),
                compact: true,
                ..NumberFormat::default()
            }),
            ..TextColumn::default()
        }));
        assert_eq!((&excerpt["html"], &excerpt["words"]), (&json!(true), &json!(12)));
        assert_eq!(
            [&excerpt["size"], &excerpt["weight"], &excerpt["fontFamily"]],
            [&json!("xs"), &json!("semibold"), &json!("mono")]
        );
        assert_eq!(
            [&excerpt["dateStyle"], &excerpt["timeStyle"], &excerpt["dateTooltip"]],
            [&json!("long"), &json!("short"), &json!("since")]
        );
        assert_eq!(excerpt["timezone"], json!("Asia/Ho_Chi_Minh"));
        assert_eq!(
            [
                &excerpt["bulleted"],
                &excerpt["expandableLimitedList"],
                &excerpt["separator"]
            ],
            [&json!(true), &json!(true), &json!(",")]
        );
        assert_eq!(
            excerpt["numeric"],
            json!({ "divideBy": 100, "locale": "vi-VN", "compact": true })
        );
    }
}
