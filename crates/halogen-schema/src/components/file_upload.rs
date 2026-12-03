use serde::{Deserialize, Serialize};

#[cfg(test)]
use ts_rs::TS;

use super::{FieldBase, is_false};

/// A drop zone that uploads files as they are chosen. Each upload answers an opaque token, which the
/// field submits in the file's place; a file the record already holds is submitted as its stored
/// path. The value is a path or a token, or `null`, or with `multiple`, a list of them.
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
    /// Whether the user may reorder the files of a list.
    #[serde(default, skip_serializing_if = "is_false")]
    pub reorderable: bool,
    /// Whether the files are images, which the field previews.
    #[serde(default, skip_serializing_if = "is_false")]
    pub image: bool,
    /// The MIME types, such as `application/pdf` or `image/*`, or the extensions, such as `pdf`, that
    /// the file picker offers. The server checks each upload's content against them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accepted_file_types: Vec<String>,
    /// The largest file the field takes, in kilobytes of 1,024 bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_size: Option<u32>,
}

builtin!(FileUpload);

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
        }));
        assert_eq!(gallery["component"], json!("FileUpload"));
        assert_eq!(
            (&gallery["multiple"], &gallery["reorderable"], &gallery["image"]),
            (&json!(true), &json!(true), &json!(true))
        );
        assert_eq!(gallery["acceptedFileTypes"], json!(["image/png", "pdf"]));
        assert_eq!(gallery["maxSize"], json!(2048));

        let cover = round_trip(BuiltinComponent::FileUpload(FileUpload {
            field: field("cover"),
            ..FileUpload::default()
        }));
        for absent in ["multiple", "reorderable", "image", "acceptedFileTypes", "maxSize"] {
            assert!(cover.get(absent).is_none(), "{absent}");
        }
    }
}
