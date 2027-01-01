use halogen::HoldsValue;
use halogen::custom::{CustomColumn, CustomEntry, CustomField, HostColumn, HostEntry, HostField};
use halogen::form::FormValue;
use halogen::i18n::Label;
use halogen::table::Computed;
use laravel::db::Value;
use laravel::model::{Column, Model};
use serde::ser::SerializeStruct;
use serde::{Deserialize, Serialize, Serializer};

use crate::camera::CameraLabels;
use crate::{BarcodeFormat, IMAGE, INPUT, ValidBarcode};

pub(crate) type Code<M> = Box<dyn Fn(&M) -> String + Send + Sync>;

/// The code of a record of the model `M`, for a form, a list, its page and its labels. `V` is the type of the column
/// that holds it, `String` or `Option<String>`, and `()` for a computed code.
pub struct Barcode<M, V = ()> {
    column: Option<Column<M, V>>,
    code: Code<M>,
    format: BarcodeFormat,
    label: Label,
    has_text: bool,
}

impl<M: Model, V: HoldsValue<String> + 'static> Barcode<M, V> {
    /// The code in `column`, such as `Barcode::new(Product::barcode).format(BarcodeFormat::Ean13)`.
    pub fn new(column: Column<M, V>) -> Self {
        let name = column.name();
        Self {
            column: Some(column),
            code: Box::new(move |record| text_in(record, name)),
            format: BarcodeFormat::default(),
            label: "Barcode".into(),
            has_text: true,
        }
    }

    /// A text input that checks the code against its format. A hand scanner types the code and presses Enter, which
    /// goes on to the next input.
    pub fn input(self) -> HostField<M, V>
    where
        V: FormValue,
    {
        let column = self.column.expect("a code that a column holds, as `new` makes it");
        ScannedText::new(column, InputProps { format: self.format })
            .label(self.label)
            .rule(ValidBarcode(self.format))
    }
}

impl<M: 'static> Barcode<M> {
    /// A code that no column holds, such as the address that a QR code opens. A record for which `code` gives an empty
    /// text has none:
    ///
    /// ```ignore
    /// Barcode::computed(|product: &Product| format!("https://example.com/p/{}", product.slug))
    ///     .format(BarcodeFormat::QrCode)
    /// ```
    pub fn computed(code: impl Fn(&M) -> String + Send + Sync + 'static) -> Self {
        Self {
            column: None,
            code: Box::new(code),
            format: BarcodeFormat::default(),
            label: "Barcode".into(),
            has_text: true,
        }
    }
}

impl<M: 'static, V> Barcode<M, V> {
    /// Sets how the code is drawn, [`BarcodeFormat::Code128`] by default.
    pub fn format(mut self, format: BarcodeFormat) -> Self {
        self.format = format;
        self
    }

    /// Names the code, "Barcode" by default.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.label = label.into();
        self
    }

    /// Leaves out the characters under the bars.
    pub fn without_text(mut self) -> Self {
        self.has_text = false;
        self
    }

    /// A column named `name` of the code as a picture.
    pub fn column(self, name: &'static str) -> HostColumn<M, Option<String>, Computed> {
        let (label, code, props) = self.drawn();
        <Image as CustomColumn>::computed(name, props, move |record: &M| shown(&code, record)).label(label)
    }

    /// An entry named `name` of the code as a picture.
    pub fn entry(self, name: &'static str) -> HostEntry<M> {
        let (label, code, props) = self.drawn();
        <Image as CustomEntry>::computed(name, props, move |record: &M| shown(&code, record)).label(label)
    }

    pub(crate) fn drawn(self) -> (Label, Code<M>, ImageProps) {
        let props = ImageProps {
            format: self.format,
            has_text: self.has_text,
        };
        (self.label, self.code, props)
    }
}

fn shown<M>(code: &Code<M>, record: &M) -> Option<String> {
    Some(code(record)).filter(|code| !code.is_empty())
}

/// The text that the column `name` holds in `record`, which is empty for null.
pub(crate) fn text_in<M: Model>(record: &M, name: &str) -> String {
    let column = M::META.columns.iter().find(|column| column.name == name);
    match column.map(|column| (column.value)(record)) {
        Some(Value::Text(Some(text))) => text.into_owned(),
        _ => String::new(),
    }
}

struct ScannedText;

impl CustomField for ScannedText {
    const COMPONENT: &'static str = INPUT;
    type Props = InputProps;
    type Value = String;
}

struct Image;

impl CustomColumn for Image {
    const COMPONENT: &'static str = IMAGE;
    type Props = ImageProps;
    type Value = String;
}

impl CustomEntry for Image {
    const COMPONENT: &'static str = IMAGE;
    type Props = ImageProps;
    type Value = String;
}

struct InputProps {
    format: BarcodeFormat,
}

// They serialize for each request, whose panel has a camera or not.
impl Serialize for InputProps {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut props = serializer.serialize_struct("InputProps", 2)?;
        props.serialize_field("format", &self.format)?;
        props.serialize_field("camera", &CameraLabels::of_the_panel())?;
        props.end()
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ImageProps {
    pub(crate) format: BarcodeFormat,
    has_text: bool,
}
