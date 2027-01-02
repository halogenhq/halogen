//! The plain content that a form shows among its components and never writes: text, icons, images and lists.

use std::marker::PhantomData;

use super::{Shown, content, infolist_content};
use crate::i18n::Label;
use crate::schema::{self, Color, ColumnSpan, Responsive};

/// A line of text among a form's components, in the muted text's color unless
/// [`color`](Self::color) sets one.
///
/// ```ignore
/// prime::Text::new("Readers see a post once it is published.")
/// ```
pub struct Text<M> {
    spec: TextSpec,
    model: PhantomData<fn() -> M>,
}

struct TextSpec {
    content: Label,
    color: Option<Color>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    shown: Shown,
}

impl<M> std::fmt::Debug for Text<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Text")
            .field("content", &self.spec.content)
            .finish_non_exhaustive()
    }
}

impl<M> Text<M> {
    /// Text that reads `content`, which reads in the request's locale.
    pub fn new(content: impl Into<Label>) -> Self {
        Self {
            spec: TextSpec {
                content: content.into(),
                color: None,
                column_span: Responsive::default(),
                column_start: Responsive::default(),
                column_order: Responsive::default(),
                shown: Shown::default(),
            },
            model: PhantomData,
        }
    }

    /// Colors the text.
    pub fn color(mut self, color: Color) -> Self {
        self.spec.color = Some(color);
        self
    }
}

impl TextSpec {
    fn to_builtin(&self) -> schema::prime::Text {
        schema::prime::Text {
            content: self.content.text(),
            color: self.color,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility: self.shown.visibility.clone(),
        }
    }
}

content!(Text, TextSpec, "text");
infolist_content!(Text, TextSpec, "text");

/// An icon among a form's components, in the muted text's color unless [`color`](Self::color) sets
/// one. It is decorative unless [`label`](Self::label) says what it means.
///
/// ```ignore
/// prime::Icon::new(Icon::Lock).label("Only admins see this")
/// ```
pub struct Icon<M> {
    spec: IconSpec,
    model: PhantomData<fn() -> M>,
}

struct IconSpec {
    icon: schema::Icon,
    color: Option<Color>,
    label: Option<Label>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    shown: Shown,
}

impl<M> std::fmt::Debug for Icon<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Icon")
            .field("label", &self.spec.label)
            .finish_non_exhaustive()
    }
}

impl<M> Icon<M> {
    /// Shows `icon`.
    pub fn new(icon: schema::Icon) -> Self {
        Self {
            spec: IconSpec {
                icon,
                color: None,
                label: None,
                column_span: Responsive::default(),
                column_start: Responsive::default(),
                column_order: Responsive::default(),
                shown: Shown::default(),
            },
            model: PhantomData,
        }
    }

    /// Colors the icon.
    pub fn color(mut self, color: Color) -> Self {
        self.spec.color = Some(color);
        self
    }

    /// Says what the icon means, for assistive technology and in a tooltip.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.spec.label = Some(label.into());
        self
    }
}

impl IconSpec {
    fn to_builtin(&self) -> schema::prime::Icon {
        schema::prime::Icon {
            icon: self.icon,
            color: self.color,
            label: self.label.as_ref().map(Label::text),
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility: self.shown.visibility.clone(),
        }
    }
}

content!(Icon, IconSpec, "icon");
infolist_content!(Icon, IconSpec, "icon");

/// An image among a form's components. It fills its column unless [`width`](Self::width) sets its
/// size. [`new`](Self::new) takes its text alternative, and [`decorative`](Self::decorative) makes
/// one that has none, so that no image goes without a decision about it.
///
/// ```ignore
/// prime::Image::new("/images/stream-setup.png", "The stream key field in the streaming app")
/// ```
pub struct Image<M> {
    spec: ImageSpec,
    model: PhantomData<fn() -> M>,
}

struct ImageSpec {
    url: String,
    alt: Option<Label>,
    width: Option<u32>,
    height: Option<u32>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    shown: Shown,
}

impl<M> std::fmt::Debug for Image<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Image")
            .field("url", &self.spec.url)
            .field("alt", &self.spec.alt)
            .field("width", &self.spec.width)
            .field("height", &self.spec.height)
            .finish_non_exhaustive()
    }
}

impl<M> Image<M> {
    /// The image at `url`, which `alt` describes for those who can't see it, which reads in the request's locale.
    pub fn new(url: impl Into<String>, alt: impl Into<Label>) -> Self {
        Self::with_alt(url.into(), Some(alt.into()))
    }

    /// The image at `url`, which only decorates, so that assistive technology passes over it.
    pub fn decorative(url: impl Into<String>) -> Self {
        Self::with_alt(url.into(), None)
    }

    fn with_alt(url: String, alt: Option<Label>) -> Self {
        Self {
            spec: ImageSpec {
                url,
                alt,
                width: None,
                height: None,
                column_span: Responsive::default(),
                column_start: Responsive::default(),
                column_order: Responsive::default(),
                shown: Shown::default(),
            },
            model: PhantomData,
        }
    }

    /// Sets the image's width in CSS pixels.
    pub fn width(mut self, width: u32) -> Self {
        self.spec.width = Some(width);
        self
    }

    /// Sets the image's height in CSS pixels. Without it, the image keeps its proportions.
    pub fn height(mut self, height: u32) -> Self {
        self.spec.height = Some(height);
        self
    }
}

impl ImageSpec {
    fn to_builtin(&self) -> schema::prime::Image {
        schema::prime::Image {
            url: self.url.clone(),
            alt: self.alt.as_ref().map(Label::text),
            image_width: self.width,
            image_height: self.height,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility: self.shown.visibility.clone(),
        }
    }
}

content!(Image, ImageSpec, "image");
infolist_content!(Image, ImageSpec, "image");

/// A bulleted list of lines among a form's components, such as the steps that a page asks for.
///
/// ```ignore
/// UnorderedList::new(["Pick the publication date", "Check the cover", "Send it to the printer"])
/// ```
pub struct UnorderedList<M> {
    spec: UnorderedListSpec,
    model: PhantomData<fn() -> M>,
}

struct UnorderedListSpec {
    items: Vec<Label>,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    shown: Shown,
}

impl<M> std::fmt::Debug for UnorderedList<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UnorderedList")
            .field("items", &self.spec.items)
            .finish_non_exhaustive()
    }
}

impl<M> UnorderedList<M> {
    /// A list of `items`, in order.
    pub fn new<I: Into<Label>>(items: impl IntoIterator<Item = I>) -> Self {
        Self {
            spec: UnorderedListSpec {
                items: items.into_iter().map(Into::into).collect(),
                column_span: Responsive::default(),
                column_start: Responsive::default(),
                column_order: Responsive::default(),
                shown: Shown::default(),
            },
            model: PhantomData,
        }
    }
}

impl UnorderedListSpec {
    fn to_builtin(&self) -> schema::prime::UnorderedList {
        schema::prime::UnorderedList {
            items: self.items.iter().map(Label::text).collect(),
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility: self.shown.visibility.clone(),
        }
    }
}

content!(UnorderedList, UnorderedListSpec, "list");
infolist_content!(UnorderedList, UnorderedListSpec, "list");

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::form::{Form, FormComponent, Operation, Toggle, field};
    use crate::model_column::fixtures::Post;

    fn one(component: impl FormComponent<Post>) -> Value {
        serde_json::to_value(Box::new(component).into_spec().to_schema()).unwrap()
    }

    #[test]
    fn primes_write_nothing_and_show_their_content() {
        let form = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED),
            Text::new("Readers see it at once.").color(Color::Warning),
            Icon::new(schema::Icon::Lock).label("Locked"),
            Image::new("/cover.png", "The cover").width(320),
            Image::decorative("/rule.png").hidden_on(Operation::Create),
            UnorderedList::new(["Pick a date", "Check the cover"]).visible_when(field(Post::PUBLISHED).is_true()),
        ));
        assert_eq!(form.spec.writable(Operation::Edit), ["published"]);
        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let components = &schema["components"];
        assert_eq!(
            components[1],
            json!({ "component": "Text", "content": "Readers see it at once.", "color": "warning" })
        );
        assert_eq!(
            components[2],
            json!({ "component": "Icon", "icon": "lock", "label": "Locked" })
        );
        assert_eq!(
            components[3],
            json!({ "component": "Image", "url": "/cover.png", "alt": "The cover", "imageWidth": 320 })
        );
        assert_eq!(
            components[4],
            json!({ "component": "Image", "url": "/rule.png", "hiddenOn": ["create"] })
        );
        assert_eq!(components[5]["items"], json!(["Pick a date", "Check the cover"]));
        assert_eq!(
            components[5]["visibleWhen"],
            json!({ "op": "isTrue", "field": "published" })
        );
        assert_eq!(
            one(Text::new("Wide").column_span_full())["columnSpan"],
            json!({ "default": "full" })
        );
    }
}
