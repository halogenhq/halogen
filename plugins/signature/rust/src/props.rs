use halogen::i18n::{Label, formatting_locale, timezone};
use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

/// What the `SignaturePad` element receives as `props`, which `resources/js/halogen/signature-pad.schema.json`
/// describes.
#[derive(Serialize)]
pub(crate) struct PadProps {
    statement: Option<Label>,
    #[serde(flatten)]
    reader: Reader,
    labels: PadLabels,
}

impl PadProps {
    pub(crate) fn new(statement: Option<Label>) -> Self {
        Self {
            statement,
            reader: Reader,
            labels: PadLabels::default(),
        }
    }
}

/// What the `SignatureEntry` element receives as `props`, which `resources/js/halogen/signature-entry.schema.json`
/// describes.
#[derive(Serialize)]
pub(crate) struct EntryProps {
    #[serde(flatten)]
    reader: Reader,
    labels: EntryLabels,
}

impl EntryProps {
    pub(crate) fn new() -> Self {
        Self {
            reader: Reader,
            labels: EntryLabels::default(),
        }
    }
}

// How the panel writes dates for whoever reads it, asked as the props encode, which each request does.
struct Reader;

impl Serialize for Reader {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut reader = serializer.serialize_struct("Reader", 2)?;
        reader.serialize_field("locale", &formatting_locale())?;
        reader.serialize_field("timeZone", timezone().iana_name().unwrap_or("UTC"))?;
        reader.end()
    }
}

// The words that the elements show, labels that read in each request's locale. An element fills `:name` and `:date`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EntryLabels {
    none: Label,
    picture: Label,
    signed: Label,
    signed_typed: Label,
}

impl Default for EntryLabels {
    fn default() -> Self {
        Self {
            none: "Not signed".into(),
            picture: "Signature of :name".into(),
            signed: "Signed on :date".into(),
            signed_typed: "Signed with a typed name on :date".into(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PadLabels {
    #[serde(flatten)]
    entry: EntryLabels,
    signer: Label,
    canvas: Label,
    undo: Label,
    clear: Label,
    use_name: Label,
    accept: Label,
    accepted: Label,
    sign_again: Label,
    remove: Label,
    removed: Label,
    keep: Label,
    need_name: Label,
    need_signature: Label,
    name_used: Label,
    undone: Label,
    cleared: Label,
    uploading: Label,
    failed: Label,
}

impl Default for PadLabels {
    fn default() -> Self {
        Self {
            entry: EntryLabels::default(),
            signer: "Signer's name".into(),
            canvas: "Sign here".into(),
            undo: "Undo".into(),
            clear: "Clear".into(),
            use_name: "Use the name as the signature".into(),
            accept: "Accept".into(),
            accepted: "Accepted. It's stored with the form.".into(),
            sign_again: "Sign again".into(),
            remove: "Clear the signature".into(),
            removed: "Saving the form clears the signature.".into(),
            keep: "Keep the signature".into(),
            need_name: "Type the signer's name first.".into(),
            need_signature: "Sign in the box first, or use the name as the signature.".into(),
            name_used: "The name is the signature.".into(),
            undone: "The last stroke is gone.".into(),
            cleared: "The box is empty.".into(),
            uploading: "Uploading the signature".into(),
            failed: "The signature couldn't be uploaded.".into(),
        }
    }
}
