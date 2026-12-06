use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{EntryBase, is_false};

/// An entry that shows the image at its value's URL, or the images of a list of URLs, as an
/// [`ImageColumn`](super::ImageColumn) does. Each image has `alt` as its text alternative, or is
/// `decorative` and has none.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ImageEntry {
    /// The props every entry has.
    #[serde(flatten)]
    pub entry: EntryBase,
    /// The text alternative of each image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    /// Whether the images are decorative, with an empty `alt`, so assistive technology skips them.
    #[serde(default, skip_serializing_if = "is_false")]
    pub decorative: bool,
    /// Whether the images are cropped to circles.
    #[serde(default, skip_serializing_if = "is_false")]
    pub circular: bool,
    /// The height of each image, in CSS pixels. It defaults to 128.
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
    /// The width of each image, in CSS pixels. It follows the image's own proportions by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_width: Option<u16>,
    /// Whether the images are cropped to squares.
    #[serde(default, skip_serializing_if = "is_false")]
    pub square: bool,
    /// The width of the ring that sets stacked images apart, in CSS pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ring: Option<u8>,
    /// How far each stacked image overlaps the one before it, in CSS pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overlap: Option<u8>,
    /// Whether the images of a list wrap onto more lines, rather than staying on one.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap: bool,
}

builtin!(ImageEntry);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::entry;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let cover = round_trip(BuiltinComponent::ImageEntry(ImageEntry {
            entry: entry("cover"),
            alt: Some("Cover".into()),
            circular: true,
            size: Some(96),
            default_url: Some("/cover.png".into()),
            ..ImageEntry::default()
        }));
        assert_eq!(cover["component"], json!("ImageEntry"));
        assert_eq!((&cover["alt"], &cover["circular"]), (&json!("Cover"), &json!(true)));
        assert_eq!(
            (&cover["size"], &cover["defaultUrl"]),
            (&json!(96), &json!("/cover.png"))
        );
        assert!(cover.get("decorative").is_none());

        let gallery = round_trip(BuiltinComponent::ImageEntry(ImageEntry {
            entry: entry("gallery"),
            decorative: true,
            stacked: true,
            limit: Some(3),
            ..ImageEntry::default()
        }));
        assert_eq!(
            (&gallery["decorative"], &gallery["stacked"], &gallery["limit"]),
            (&json!(true), &json!(true), &json!(3))
        );
        assert!(gallery.get("alt").is_none());
    }
}
