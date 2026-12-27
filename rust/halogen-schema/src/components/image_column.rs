use serde::{Deserialize, Serialize};

use super::{ColumnBase, is_false};

/// A column that shows the image at its value's URL, or a stack of the images of a list of URLs.
/// Each image has `alt` as its text alternative, or is `decorative` and has none.
/// The value may be a list of [`NamedImage`](crate::props::NamedImage)s, whose own names describe them.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageColumn {
    /// The props every column has.
    #[serde(flatten)]
    pub column: ColumnBase,
    /// The text alternative of each image.
    pub alt: Option<String>,
    /// Whether the images are decorative, with an empty `alt`, so assistive technology skips them.
    #[serde(default, skip_serializing_if = "is_false")]
    pub decorative: bool,
    /// Whether the images are cropped to circles.
    #[serde(default, skip_serializing_if = "is_false")]
    pub circular: bool,
    /// The height of each image, in CSS pixels. It defaults to 40.
    pub size: Option<u16>,
    /// The URL of the image shown for a missing value.
    pub default_url: Option<String>,
    /// Whether the images of a list overlap.
    #[serde(default, skip_serializing_if = "is_false")]
    pub stacked: bool,
    /// Whether the images are ones that the server loads apart from the record, which the cell shows a
    /// placeholder for until the page's `lazy_states` holds them.
    #[serde(default, skip_serializing_if = "is_false")]
    pub lazy: bool,
    /// How many images of a list show, followed by how many more there are.
    pub limit: Option<u32>,
    /// Whether an image opens over the page, where the user zooms it and goes on to the others. Each
    /// image that the server checked is a [`FileDetails`](crate::props::FileDetails) in the value in
    /// place of its URL.
    #[serde(default, skip_serializing_if = "is_false")]
    pub openable: bool,
    /// The width of each image, in CSS pixels. Without one, an image keeps its aspect ratio at its
    /// height.
    pub image_width: Option<u16>,
    /// Whether the images are cropped to squares.
    #[serde(default, skip_serializing_if = "is_false")]
    pub square: bool,
    /// The width of the ring around each stacked image, in CSS pixels. It defaults to 2.
    pub ring: Option<u8>,
    /// How far each stacked image overlaps the one before it, in CSS pixels. It defaults to 8.
    pub overlap: Option<u8>,
    /// Whether the images of a list wrap onto more lines, rather than staying on one.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap: bool,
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

        let photos = round_trip(BuiltinColumn::ImageColumn(ImageColumn {
            column: column("photos"),
            decorative: true,
            image_width: Some(48),
            square: true,
            ring: Some(3),
            overlap: Some(12),
            wrap: true,
            ..ImageColumn::default()
        }));
        assert_eq!((&photos["imageWidth"], &photos["square"]), (&json!(48), &json!(true)));
        assert_eq!(
            [&photos["ring"], &photos["overlap"], &photos["wrap"]],
            [&json!(3), &json!(12), &json!(true)]
        );
    }
}
