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
    /// Whether the URL that a row carries for the cell opens in a new tab.
    #[serde(default, skip_serializing_if = "is_false")]
    pub open_url_in_new_tab: bool,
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
