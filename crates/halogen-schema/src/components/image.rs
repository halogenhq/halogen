use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{Breakpoints, ColumnSpan, Visibility};

/// An image among a form's components, which writes nothing: one with its text alternative, or a
/// decorative one, which assistive technology skips.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS), ts(rename = "ImagePrime"))]
#[serde(rename_all = "camelCase")]
pub struct Image {
    /// The image's URL.
    pub url: String,
    /// The image's text alternative. A decorative image has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    /// The image's width in CSS pixels. Without it, the image fills its column.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_width: Option<u32>,
    /// The image's height in CSS pixels. Without it, the image keeps its proportions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_height: Option<u32>,
    /// How many of its parent's grid columns the image spans. It defaults to all of them.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_span: Breakpoints<ColumnSpan>,
    /// The column of its parent's grid that the image starts at.
    #[serde(default, skip_serializing_if = "Breakpoints::is_empty")]
    pub column_start: Breakpoints<u8>,
    /// When the image is hidden.
    #[serde(flatten)]
    pub visibility: Visibility,
}

builtin!(Image);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let image = round_trip(BuiltinComponent::Image(Image {
            url: "/images/masthead.png".into(),
            alt: Some("The Forge".into()),
            image_height: Some(48),
            ..Image::default()
        }));
        assert_eq!(
            image,
            json!({ "component": "Image", "url": "/images/masthead.png", "alt": "The Forge", "imageHeight": 48 })
        );
    }
}
