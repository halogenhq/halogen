use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{ColumnBase, is_false};

/// A column that shows the image at its value's URL, or a stack of the images of a list of URLs.
/// Each image has `alt` as its text alternative, or is `decorative` and has none.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ImageColumn {
    /// The props every column has.
    #[serde(flatten)]
    pub column: ColumnBase,
    /// The text alternative of each image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    /// Whether the images are decorative, with an empty `alt`, so assistive technology skips them.
    #[serde(default, skip_serializing_if = "is_false")]
    pub decorative: bool,
    /// Whether the images are cropped to circles.
    #[serde(default, skip_serializing_if = "is_false")]
    pub circular: bool,
    /// The height of each image, in CSS pixels. It defaults to 40.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u16>,
    /// The URL of the image shown for a missing value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_url: Option<String>,
    /// Whether the images of a list overlap.
    #[serde(default, skip_serializing_if = "is_false")]
    pub stacked: bool,
    /// How many images of a list show, followed by how many more there are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

builtin_column!(ImageColumn);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinColumn;
    use crate::components::column::column;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let avatars = round_trip(BuiltinColumn::ImageColumn(ImageColumn {
            column: column("avatars"),
            alt: Some("Avatar".into()),
            circular: true,
            size: Some(32),
            default_url: Some("/avatar.png".into()),
            stacked: true,
            limit: Some(3),
            ..ImageColumn::default()
        }));
        assert_eq!(avatars["component"], json!("ImageColumn"));
        assert_eq!(
            (&avatars["alt"], &avatars["circular"]),
            (&json!("Avatar"), &json!(true))
        );
        assert_eq!(
            (&avatars["size"], &avatars["defaultUrl"]),
            (&json!(32), &json!("/avatar.png"))
        );
        assert_eq!((&avatars["stacked"], &avatars["limit"]), (&json!(true), &json!(3)));
        assert!(avatars.get("decorative").is_none());

        let cover = round_trip(BuiltinColumn::ImageColumn(ImageColumn {
            column: column("cover"),
            decorative: true,
            ..ImageColumn::default()
        }));
        assert_eq!(cover["decorative"], json!(true));
        assert!(cover.get("alt").is_none());
    }
}
