use std::marker::PhantomData;

use crate::form::List;
use crate::model_column::{ImageUrl, ModelColumn};
use crate::schema;
use crate::table::{Column, TableColumn, column};

/// Shows the image at a column's URL, or the images of a list of URLs. `V` is the column's value
/// type: an image's URL, or a JSON array of them (see [`ImageUrl`]).
///
/// Every image needs a text alternative, so `A` is whether the column has one: an image column is a
/// table's column only once [`alt`](Self::alt) describes its images or [`decorative`](Self::decorative)
/// says they need none (D37).
///
/// ```ignore
/// ImageColumn::new(User::avatar).alt("Avatar").circular().size(32)
/// ImageColumn::new(Post::cover).decorative().default_url("/images/cover.png")
/// ImageColumn::new(Team::avatars).alt("Member").circular().stacked().limit(3)
/// ```
pub struct ImageColumn<M, V, A = Undescribed> {
    column: Column,
    builtin: schema::ImageColumn,
    model: PhantomData<fn() -> M>,
    value: PhantomData<fn() -> (V, A)>,
}

/// An [`ImageColumn`] whose images have no text alternative yet, which isn't a table's column.
#[derive(Debug)]
pub enum Undescribed {}

/// An [`ImageColumn`] made accessible by [`alt`](ImageColumn::alt) or
/// [`decorative`](ImageColumn::decorative).
#[derive(Debug)]
pub enum Described {}

impl<M, V> ImageColumn<M, V> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: ImageUrl,
    {
        Self {
            column: Column::new(column.name()),
            builtin: schema::ImageColumn::default(),
            model: PhantomData,
            value: PhantomData,
        }
    }

    /// Describes each image with `alt`, the text that assistive technology reads in its place.
    pub fn alt(mut self, alt: impl Into<String>) -> ImageColumn<M, V, Described> {
        self.builtin.alt = Some(alt.into());
        self.described()
    }

    /// Marks the images as decorative: they add nothing that the row doesn't say, so assistive
    /// technology skips them.
    pub fn decorative(mut self) -> ImageColumn<M, V, Described> {
        self.builtin.decorative = true;
        self.described()
    }

    fn described(self) -> ImageColumn<M, V, Described> {
        ImageColumn {
            column: self.column,
            builtin: self.builtin,
            model: PhantomData,
            value: PhantomData,
        }
    }
}

impl<M, V, A> ImageColumn<M, V, A> {
    /// Lets users sort the table by this column.
    pub fn sortable(mut self) -> Self {
        self.column.set_sortable();
        self
    }

    /// Crops the images to circles.
    pub fn circular(mut self) -> Self {
        self.builtin.circular = true;
        self
    }

    /// Sets the height of each image, in CSS pixels. It defaults to 40.
    pub fn size(mut self, pixels: u16) -> Self {
        self.builtin.size = Some(pixels);
        self
    }

    /// Shows the image at `url` when the record has no value.
    pub fn default_url(mut self, url: impl Into<String>) -> Self {
        self.builtin.default_url = Some(url.into());
        self
    }

    /// Overlaps the images of a list.
    pub fn stacked(mut self) -> Self
    where
        V: List,
    {
        self.builtin.stacked = true;
        self
    }

    /// Shows the first `images` images of a list, followed by how many more there are.
    pub fn limit(mut self, images: u32) -> Self
    where
        V: List,
    {
        self.builtin.limit = Some(images);
        self
    }
}

column!(ImageColumn<V, A>);

impl<M: 'static, V: 'static> TableColumn<M> for ImageColumn<M, V, Described> {
    fn to_schema(&self) -> schema::Column {
        schema::ImageColumn {
            column: self.column.base(),
            ..self.builtin.clone()
        }
        .into()
    }

    fn column(&self) -> &Column {
        &self.column
    }

    fn column_mut(&mut self) -> &mut Column {
        &mut self.column
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::model_column::fixtures::Post;

    fn schema<V: 'static>(column: ImageColumn<Post, V, Described>) -> Value {
        serde_json::to_value(column.to_schema()).unwrap()
    }

    #[test]
    fn an_image_is_described_or_decorative() {
        let cover = schema(ImageColumn::new(Post::BODY).alt("Cover").circular().size(48));
        assert_eq!(cover["component"], json!("ImageColumn"));
        assert_eq!((&cover["alt"], &cover["circular"]), (&json!("Cover"), &json!(true)));
        assert_eq!(cover["size"], json!(48));
        assert!(cover.get("decorative").is_none());

        let cover = schema(ImageColumn::new(Post::TITLE).default_url("/cover.png").decorative());
        assert_eq!(cover["decorative"], json!(true));
        assert_eq!(cover["defaultUrl"], json!("/cover.png"));
        assert!(cover.get("alt").is_none());
    }

    #[test]
    fn a_list_of_images_stacks() {
        let tags = schema(ImageColumn::new(Post::TAGS).alt("Tag").stacked().limit(3).sortable());
        assert_eq!((&tags["stacked"], &tags["limit"]), (&json!(true), &json!(3)));
        assert_eq!(tags["sortable"], json!(true));
    }
}
