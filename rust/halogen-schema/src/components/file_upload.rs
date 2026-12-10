use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A drop zone that uploads files as they are chosen. Each upload answers an opaque token, which the
/// field submits in the file's place; a file the record already holds is submitted as its stored
/// path. The value is a path or a token, or `null`, or with `multiple`, a list of them.
///
/// An image may pass through the browser before it uploads: turned upright by its EXIF orientation,
/// cropped by the user in the image editor or to `automaticallyCropTo`, and scaled down to
/// `automaticallyResizeToWidth`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FileUpload {
    /// The props every field has.
    #[serde(flatten)]
    pub field: FieldBase,
    /// Whether the field holds a list of files.
    #[serde(default, skip_serializing_if = "is_false")]
    pub multiple: bool,
    /// Whether the user may reorder the files of a list, by dragging them or with the keyboard.
    #[serde(default, skip_serializing_if = "is_false")]
    pub reorderable: bool,
    /// Whether each file of a reorderable list also has buttons that move it up and down.
    #[serde(default, skip_serializing_if = "is_false")]
    pub reorderable_with_buttons: bool,
    /// Whether the files are images, which the field previews.
    #[serde(default, skip_serializing_if = "is_false")]
    pub image: bool,
    /// Whether the field is a round portrait: one image, shown in a circle, which a square crop
    /// fills.
    #[serde(default, skip_serializing_if = "is_false")]
    pub avatar: bool,
    /// The MIME types, such as `application/pdf` or `image/*`, or the extensions, such as `pdf`, that
    /// the file picker offers. The server checks each upload's content against them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accepted_file_types: Vec<String>,
    /// The smallest file the field takes, in kilobytes of 1,024 bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_size: Option<u32>,
    /// The largest file the field takes, in kilobytes of 1,024 bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_size: Option<u32>,
    /// How many files a list holds at least.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_files: Option<u32>,
    /// How many files a list holds at most.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_files: Option<u32>,
    /// The bounds of an image's width and height, in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_dimensions: Option<ImageDimensions>,
    /// The shape that an image must have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_aspect_ratio: Option<AspectRatio>,
    /// Whether the user crops, turns and flips an image before it uploads.
    #[serde(default, skip_serializing_if = "is_false")]
    pub image_editor: bool,
    /// The shapes that the image editor offers, the first chosen at first. Empty, the crop is free,
    /// unless the field has an `imageAspectRatio`, which the editor then keeps.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub image_editor_aspect_ratios: Vec<AspectRatio>,
    /// Whether the image editor crops a circle, which leaves the image's corners transparent.
    #[serde(default, skip_serializing_if = "is_false")]
    pub circle_cropper: bool,
    /// The shape that the browser crops an image to, about its middle, before it uploads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub automatically_crop_to: Option<AspectRatio>,
    /// The width that the browser scales a wider image down to before it uploads, in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub automatically_resize_to_width: Option<u32>,
    /// Whether each stored file offers a link that downloads it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub downloadable: bool,
    /// Whether each stored file offers a link that opens it in a new tab.
    #[serde(default, skip_serializing_if = "is_false")]
    pub openable: bool,
    /// Whether the field shows its files by name alone, without an image's preview.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_previews: bool,
    /// Whether the user can't remove a file once it is chosen, only replace one or add others.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_deleting: bool,
    /// Whether pasting a file into the drop zone leaves it alone, rather than uploading it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub without_pasting: bool,
    /// How the files are laid out: a list, unless set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub panel_layout: Option<PanelLayout>,
    /// Whether new files join the end of a list rather than its start.
    #[serde(default, skip_serializing_if = "is_false")]
    pub append_files: bool,
    /// How many files of the field upload at once at most; the others wait their turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_parallel_uploads: Option<u32>,
    /// The field of the form whose value holds the names that the files had on the user's
    /// computer, by path, which the field shows and downloads them under.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_names_field: Option<String>,
}

builtin!(FileUpload);

/// A shape, as its width over its height, such as 16:9.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct AspectRatio {
    /// The width's share.
    pub width: u32,
    /// The height's share.
    pub height: u32,
}

impl AspectRatio {
    /// One by one.
    pub const SQUARE: Self = Self::new(1, 1);

    /// `width` over `height`, as `AspectRatio::new(16, 9)`.
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }
}

/// The bounds of an image's width and height, in pixels, each optional.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ImageDimensions {
    /// How wide the image is at least.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_width: Option<u32>,
    /// How wide the image is at most.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_width: Option<u32>,
    /// How tall the image is at least.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_height: Option<u32>,
    /// How tall the image is at most.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_height: Option<u32>,
}

impl ImageDimensions {
    /// No bounds, which the methods below add to.
    pub const fn new() -> Self {
        Self {
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
        }
    }

    /// At least `pixels` wide.
    pub const fn min_width(mut self, pixels: u32) -> Self {
        self.min_width = Some(pixels);
        self
    }

    /// At most `pixels` wide.
    pub const fn max_width(mut self, pixels: u32) -> Self {
        self.max_width = Some(pixels);
        self
    }

    /// At least `pixels` tall.
    pub const fn min_height(mut self, pixels: u32) -> Self {
        self.min_height = Some(pixels);
        self
    }

    /// At most `pixels` tall.
    pub const fn max_height(mut self, pixels: u32) -> Self {
        self.max_height = Some(pixels);
        self
    }
}

/// How a file upload lays out its files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum PanelLayout {
    /// One file a row, with its name beside its thumbnail.
    List,
    /// Large thumbnails side by side, for photos.
    Grid,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::BuiltinComponent;
    use crate::components::field::field;
    use crate::tests::round_trip;

    #[test]
    fn round_trips() {
        let gallery = round_trip(BuiltinComponent::FileUpload(FileUpload {
            field: field("gallery"),
            multiple: true,
            reorderable: true,
            image: true,
            accepted_file_types: vec!["image/png".into(), "pdf".into()],
            max_size: Some(2048),
            min_size: Some(16),
            min_files: Some(1),
            max_files: Some(10),
            panel_layout: Some(PanelLayout::Grid),
            append_files: true,
            max_parallel_uploads: Some(2),
            ..FileUpload::default()
        }));
        assert_eq!(gallery["component"], json!("FileUpload"));
        assert_eq!(
            (&gallery["multiple"], &gallery["reorderable"], &gallery["image"]),
            (&json!(true), &json!(true), &json!(true))
        );
        assert_eq!(gallery["acceptedFileTypes"], json!(["image/png", "pdf"]));
        assert_eq!((&gallery["minSize"], &gallery["maxSize"]), (&json!(16), &json!(2048)));
        assert_eq!((&gallery["minFiles"], &gallery["maxFiles"]), (&json!(1), &json!(10)));
        assert_eq!(gallery["panelLayout"], json!("grid"));
        assert_eq!(gallery["maxParallelUploads"], json!(2));

        let cover = round_trip(BuiltinComponent::FileUpload(FileUpload {
            field: field("cover"),
            image_aspect_ratio: Some(AspectRatio { width: 16, height: 9 }),
            image_dimensions: Some(ImageDimensions {
                min_width: Some(1200),
                ..ImageDimensions::default()
            }),
            image_editor: true,
            image_editor_aspect_ratios: vec![AspectRatio { width: 16, height: 9 }],
            automatically_resize_to_width: Some(2400),
            ..FileUpload::default()
        }));
        assert_eq!(cover["imageAspectRatio"], json!({ "width": 16, "height": 9 }));
        assert_eq!(cover["imageDimensions"], json!({ "minWidth": 1200 }));
        assert_eq!(cover["imageEditorAspectRatios"], json!([{ "width": 16, "height": 9 }]));

        let plain = round_trip(BuiltinComponent::FileUpload(FileUpload {
            field: field("slides"),
            ..FileUpload::default()
        }));
        for absent in [
            "multiple",
            "reorderable",
            "reorderableWithButtons",
            "image",
            "avatar",
            "acceptedFileTypes",
            "maxSize",
            "minFiles",
            "imageEditor",
            "downloadable",
            "withoutPreviews",
            "withoutDeleting",
            "withoutPasting",
            "panelLayout",
            "appendFiles",
            "fileNamesField",
        ] {
            assert!(plain.get(absent).is_none(), "{absent}");
        }
    }
}
