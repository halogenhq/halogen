use std::marker::PhantomData;
use std::sync::Arc;

use laravel::validation::{InvalidInput, Rule};
use serde_json::{Map, Value};
use sqlx::types::Json;

use super::repeater::{ItemForm, Items, MAX_ITEMS_FOR_PROCESSING, check_item_form};
use crate::action::Input;
use crate::form::{Field, Form, FormValue, Operation, RuleKind, field};
use crate::model_column::ModelColumn;
use crate::resource::BoxFuture;
use crate::schema;

/// A list of blocks of several types, each filling the form of its type, bound to a `Json<Vec<E>>`
/// column, or an `Option` of one, of an enum `E` that derives [`halogen::Blocks`](crate::Blocks).
/// Each variant of `E` is a type of block, which holds a struct that derives
/// [`halogen::Input`](crate::Input), and the derive gives `E` a typed [`Block`] per variant:
///
/// ```ignore
/// #[derive(halogen::Blocks, Serialize, Deserialize)]
/// #[serde(tag = "type", content = "data", rename_all = "snake_case")]
/// pub enum ContentBlock {
///     Heading(HeadingBlock),
///     Paragraph(ParagraphBlock),
/// }
///
/// Builder::new(Page::content)
///     .block(ContentBlock::heading, |block| {
///         block.columns(2).components((
///             TextInput::new(HeadingBlock::content).required(),
///             Select::new(HeadingBlock::level).options([("h2", "Heading 2"), ("h3", "Heading 3")]),
///         ))
///     })
///     .block(ContentBlock::paragraph, |block| {
///         block.components((Textarea::new(ParagraphBlock::content).required(),))
///     })
/// ```
///
/// The block's form takes the fields of the variant's struct, so a field of another block's fails to
/// compile. The browser sends the blocks as a JSON array of `{ "type": "heading", "data": { .. } }`
/// objects, as serde's adjacently tagged enum reads them. Builders share the runtime of a
/// [`Repeater`](crate::form::Repeater): the server validates each block's `data` with its type's
/// form, whose conditions read the block's own values, and reports its errors under its path, such
/// as `content.0.data.content`. A block of a type that the builder doesn't declare fails as
/// `content.0`. A list of more than [`MAX_ITEMS_FOR_PROCESSING`] blocks fails with a `413` before any
/// is validated.
pub struct Builder<M, E> {
    field: Field,
    blocks: Vec<(&'static str, Arc<dyn ItemForm>)>,
    schemas: Vec<schema::BuilderBlock>,
    max_items_for_processing: Option<usize>,
    min_items: Option<u32>,
    max_items: Option<u32>,
    add_action_label: Option<String>,
    addable: bool,
    deletable: bool,
    reorderable: bool,
    cloneable: bool,
    collapsible: bool,
    collapsed: bool,
    types: PhantomData<fn() -> (M, E)>,
}

impl<M, E: Blocks> Builder<M, E> {
    /// Fills `column`, a `Json<Vec<E>>` column, with blocks of the types that [`block`](Self::block)
    /// declares. It starts without any block.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: BlockList<Block = E>,
    {
        let mut field = Field::of(&column, <C::Value as BlockList>::NULLABLE);
        field.set_default(Value::Array(Vec::new()));
        field.rules_mut().add_custom(Rule::list());
        Self {
            field,
            blocks: Vec::new(),
            schemas: Vec::new(),
            max_items_for_processing: Some(MAX_ITEMS_FOR_PROCESSING),
            min_items: None,
            max_items: None,
            add_action_label: None,
            addable: true,
            deletable: true,
            reorderable: true,
            cloneable: false,
            collapsible: false,
            collapsed: false,
            types: PhantomData,
        }
        .with_items()
    }

    /// Declares the type of block `block`, whose `data` fills the form that `build` makes from an
    /// empty form of one column, as in `block(ContentBlock::heading, |block| block.components((..)))`.
    /// The renderer offers the types in the order they are declared.
    ///
    /// # Panics
    ///
    /// When the builder declares `block` already, or when a field of its form can't be an item's
    /// (see [`Repeater::schema`](crate::form::Repeater::schema)), so that the panel fails to boot.
    #[track_caller]
    pub fn block<B>(mut self, block: Block<E, B>, build: impl FnOnce(Form<B>) -> Form<B>) -> Self
    where
        B: Input + FormValue<Input = B>,
    {
        let name = self.field.name();
        assert!(
            self.blocks.iter().all(|(declared, _)| *declared != block.name),
            "the `{name}` builder declares its `{}` block twice",
            block.name
        );
        let form = build(Form::new().columns(1));
        check_item_form(&form, &format!("`{name}` builder's `{}` blocks", block.name), false);
        let schema = form.to_schema();
        self.schemas.push(schema::BuilderBlock {
            name: block.name.into(),
            label: block.label.into(),
            columns: schema.columns,
            children: schema.components,
        });
        self.blocks.push((block.name, Arc::new(form)));
        self.with_items()
    }
}

impl<M, E> Builder<M, E> {
    /// Requires at least `count` blocks, with the `min_items` rule.
    pub fn min_items(mut self, count: u32) -> Self {
        self.min_items = Some(count);
        self.field
            .rules_mut()
            .add(RuleKind::MinItems, Rule::min_items(count as usize));
        self
    }

    /// Allows at most `count` blocks, with the `max_items` rule. The renderer stops offering to add
    /// one once there are `count`.
    pub fn max_items(mut self, count: u32) -> Self {
        self.max_items = Some(count);
        self.field
            .rules_mut()
            .add(RuleKind::MaxItems, Rule::max_items(count as usize));
        self
    }

    /// Sets how many blocks the field processes, rather than [`MAX_ITEMS_FOR_PROCESSING`].
    pub fn max_items_for_processing(mut self, items: usize) -> Self {
        self.max_items_for_processing = Some(items);
        self.with_items()
    }

    /// Processes every block, however many there are.
    pub fn without_max_items_for_processing(mut self) -> Self {
        self.max_items_for_processing = None;
        self.with_items()
    }

    /// Labels the button that adds a block with `label`, rather than "Add to" and the field's label.
    pub fn add_action_label(mut self, label: impl Into<String>) -> Self {
        self.add_action_label = Some(label.into());
        self
    }

    /// Keeps the user from adding blocks. `max_items` still validates what a save submits.
    pub fn without_adding(mut self) -> Self {
        self.addable = false;
        self
    }

    /// Keeps the user from deleting blocks. `min_items` still validates what a save submits.
    pub fn without_deleting(mut self) -> Self {
        self.deletable = false;
        self
    }

    /// Keeps the user from moving blocks up and down, which they can by default.
    pub fn without_reordering(mut self) -> Self {
        self.reorderable = false;
        self
    }

    /// Lets the user add a copy of a block after it.
    pub fn cloneable(mut self) -> Self {
        self.cloneable = true;
        self
    }

    /// Lets the user collapse each block. Blocks start expanded.
    pub fn collapsible(mut self) -> Self {
        self.collapsible = true;
        self
    }

    /// Makes the blocks collapsible and starts them collapsed. A block expands when one of its
    /// fields has an error.
    pub fn collapsed(mut self) -> Self {
        self.collapsible = true;
        self.collapsed = true;
        self
    }

    /// Gives the field the blocks that the write path resolves and validates.
    fn with_items(mut self) -> Self {
        let blocks = BlockForms(self.blocks.clone());
        self.field
            .set_items(Items::new(Arc::new(blocks), self.max_items_for_processing));
        self
    }

    fn to_builtin(&self) -> schema::Builder {
        schema::Builder {
            field: self.field.base(),
            blocks: self.schemas.clone(),
            min_items: self.min_items,
            max_items: self.max_items,
            add_action_label: self.add_action_label.clone(),
            addable: self.addable,
            deletable: self.deletable,
            reorderable: self.reorderable,
            cloneable: self.cloneable,
            collapsible: self.collapsible,
            collapsed: self.collapsed,
        }
    }
}

field!(Builder<E>);

/// A type of block of the enum `E`, whose blocks hold a `B`: the typed key of a variant, which
/// `#[derive(halogen::Blocks)]` declares, as `ContentBlock::heading` for `Heading(HeadingBlock)`, and
/// which [`Builder::block`] takes.
pub struct Block<E, B> {
    name: &'static str,
    label: &'static str,
    types: PhantomData<fn() -> (E, B)>,
}

impl<E, B> Block<E, B> {
    /// The block whose blocks carry the type `name`, the variant's tag, labelled `label` where the
    /// renderer offers it.
    pub const fn new(name: &'static str, label: &'static str) -> Self {
        Self {
            name,
            label,
            types: PhantomData,
        }
    }

    /// The type that its blocks carry, which serde tags the variant with.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The block's name in the menu that adds one, and on its items.
    pub fn label(&self) -> &'static str {
        self.label
    }
}

/// An enum of blocks, which a [`Builder`] fills: each variant is a type of block that holds the
/// struct its form fills. Derive it with [`halogen::Blocks`](crate::Blocks), beside serde's
/// derives and `#[serde(tag = "type", content = "data")]`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an enum of blocks",
    label = "a builder's blocks are the variants of an enum",
    note = "derive `halogen::Blocks` on an enum with `#[serde(tag = \"type\", content = \"data\")]`, whose variants each hold a struct that derives `halogen::Input`"
)]
pub trait Blocks: FormValue<Input = Self> {}

/// A column type that holds a list of blocks, which a [`Builder`] writes: a `Json<Vec<E>>` of an enum
/// `E` that derives [`halogen::Blocks`](crate::Blocks), or an `Option` of one.
#[diagnostic::on_unimplemented(
    message = "a builder can't write a column of type `{Self}`",
    label = "this column isn't a JSON list of blocks",
    note = "`Builder::new` takes a `Json<Vec<E>>` column, or an `Option` of one, of an enum `E` that derives `halogen::Blocks`"
)]
pub trait BlockList {
    /// The enum of the blocks.
    type Block;

    /// Whether the column takes `null`.
    const NULLABLE: bool;
}

impl<E: Blocks> BlockList for Json<Vec<E>> {
    type Block = E;

    const NULLABLE: bool = false;
}

impl<E: Blocks> BlockList for Option<Json<Vec<E>>> {
    type Block = E;

    const NULLABLE: bool = true;
}

/// The forms of a builder's types of block, by the type each block names.
struct BlockForms(Vec<(&'static str, Arc<dyn ItemForm>)>);

impl BlockForms {
    fn form(&self, item: &Map<String, Value>) -> Option<&dyn ItemForm> {
        let name = item.get("type")?.as_str()?;
        let (_, form) = self.0.iter().find(|(declared, _)| *declared == name)?;
        Some(form.as_ref())
    }
}

impl ItemForm for BlockForms {
    /// Validates the block's `data` with its type's form, reporting its errors under `data`. A block
    /// without `data` fills its form with no values, and one of no declared type, or whose `data`
    /// isn't an object, isn't a block.
    fn validate<'a>(
        &'a self,
        operation: Operation,
        mut item: Map<String, Value>,
        path: &'a str,
        errors: &'a mut InvalidInput,
    ) -> BoxFuture<'a, Option<Map<String, Value>>> {
        Box::pin(async move {
            let Some(form) = self.form(&item) else {
                return Ok(None);
            };
            let data = match item.remove("data") {
                None | Some(Value::Null) => Map::new(),
                Some(Value::Object(data)) => data,
                Some(_) => return Ok(None),
            };
            let Some(data) = form.validate(operation, data, &format!("{path}.data"), errors).await? else {
                return Ok(None);
            };
            let mut block = Map::new();
            block.insert("type".into(), item.remove("type").unwrap_or_default());
            block.insert("data".into(), Value::Object(data));
            Ok(Some(block))
        })
    }

    /// The block with its `data` as the edit and View pages show it. A block of no declared type
    /// stays as it is.
    fn format(&self, item: Value) -> laravel::Result<Value> {
        let Value::Object(mut item) = item else {
            return Ok(item);
        };
        if let (Some(form), Some(data)) = (self.form(&item), item.get("data")) {
            let data = form.format(data.clone())?;
            item.insert("data".into(), data);
        }
        Ok(Value::Object(item))
    }

    /// None: a block's fields upload nothing, which `Builder::blocks` checks.
    fn upload_fields(&self) -> Vec<&Field> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use serde::{Deserialize, Serialize};
    use serde_json::json;

    use super::*;
    use crate::action::InputField;
    use crate::action::input::decode_input;
    use crate::form::{FormComponent, Select, TextInput, field};
    use crate::model_column::fixtures::Post;

    /// Runs a future that never waits, as validation without database rules doesn't.
    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    /// The blocks of a page, as `#[derive(halogen::Blocks)]` would make them.
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    #[serde(tag = "type", content = "data", rename_all = "snake_case")]
    enum ContentBlock {
        Heading(Heading),
        Spacer(Spacer),
    }

    impl ContentBlock {
        const HEADING: Block<Self, Heading> = Block::new("heading", "Heading");
        const SPACER: Block<Self, Spacer> = Block::new("spacer", "Spacer");
    }

    impl Blocks for ContentBlock {}

    impl FormValue for ContentBlock {
        type Input = Self;

        fn decode(value: Value) -> Option<Self> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Self) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Heading {
        content: String,
        level: String,
        #[serde(default)]
        anchor: Option<String>,
    }

    impl Heading {
        const CONTENT: InputField<Self, String> = InputField::new("content");
        const LEVEL: InputField<Self, String> = InputField::new("level");
        const ANCHOR: InputField<Self, Option<String>> = InputField::new("anchor");
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Spacer {
        height: i64,
    }

    impl Spacer {
        const HEIGHT: InputField<Self, i64> = InputField::new("height");
    }

    macro_rules! input {
        ($($ty:ident),*) => {$(
            impl Input for $ty {
                fn decode(values: Map<String, Value>) -> laravel::Result<Self> {
                    decode_input(values, &[])
                }
            }

            impl FormValue for $ty {
                type Input = Self;

                fn decode(value: Value) -> Option<Self> {
                    serde_json::from_value(value).ok()
                }

                fn encode(input: Self) -> Value {
                    serde_json::to_value(input).unwrap()
                }
            }
        )*};
    }

    input!(Heading, Spacer);

    /// `Post::content`, a JSON list of blocks.
    struct Content;

    impl ModelColumn<Post> for Content {
        type Value = Json<Vec<ContentBlock>>;

        fn name(&self) -> &'static str {
            "content"
        }
    }

    fn content() -> Builder<Post, ContentBlock> {
        Builder::new(Content)
            .block(ContentBlock::HEADING, |block| {
                block.columns(2).components((
                    TextInput::new(Heading::CONTENT).required().max_length(10),
                    Select::new(Heading::LEVEL).options([("h2", "Heading 2"), ("h3", "Heading 3")]),
                    TextInput::new(Heading::ANCHOR).required_when(field(Heading::LEVEL).eq("h2")),
                ))
            })
            .block(ContentBlock::SPACER, |block| {
                block.components((TextInput::new(Spacer::HEIGHT).required().min_value(1),))
            })
    }

    fn validate(form: &Form<Post>, value: Value) -> laravel::Result<Map<String, Value>> {
        let Value::Object(input) = value else { unreachable!() };
        ready(form.validate(Operation::Create, input, None, |_| -> Rule {
            unreachable!("no field is unique")
        }))
    }

    fn errors(result: laravel::Result<Map<String, Value>>) -> Vec<(String, Vec<String>)> {
        let error = result.expect_err("the input is invalid");
        let invalid = error.downcast_ref::<InvalidInput>().expect("field errors");
        invalid.errors().clone().into_iter().collect()
    }

    fn heading(content: &str) -> Value {
        json!({ "type": "heading", "data": { "content": content, "level": "h3" } })
    }

    #[test]
    fn each_block_type_and_the_list_options_reach_the_schema() {
        let builder = content()
            .min_items(1)
            .max_items(3)
            .add_action_label("Add block")
            .without_deleting()
            .cloneable()
            .collapsed();
        let schema = serde_json::to_value(FormComponent::<Post>::to_schema(&builder)).unwrap();
        assert_eq!(
            (&schema["component"], &schema["name"], &schema["default"]),
            (&json!("Builder"), &json!("content"), &json!([]))
        );
        assert_eq!(
            (&schema["minItems"], &schema["maxItems"], &schema["addActionLabel"]),
            (&json!(1), &json!(3), &json!("Add block"))
        );
        assert_eq!(
            (
                &schema["deletable"],
                &schema["cloneable"],
                &schema["collapsible"],
                &schema["collapsed"]
            ),
            (&json!(false), &json!(true), &json!(true), &json!(true))
        );
        let blocks = schema["blocks"].as_array().unwrap();
        assert_eq!(
            blocks
                .iter()
                .map(|block| (&block["name"], &block["label"], &block["columns"]))
                .collect::<Vec<_>>(),
            [
                (&json!("heading"), &json!("Heading"), &json!({ "sm": 2 })),
                (&json!("spacer"), &json!("Spacer"), &json!({ "sm": 1 })),
            ]
        );
        assert_eq!(
            blocks[0]["children"][2]["requiredWhen"],
            json!({ "op": "eq", "field": "level", "value": "h2" })
        );
    }

    #[test]
    fn each_block_is_validated_with_its_type_form_and_reported_under_its_data() {
        let form = Form::<Post>::new().components((content(),));
        let result = validate(
            &form,
            json!({ "content": [
                heading("Intro"),
                { "type": "heading", "data": { "content": "", "level": "h2" } },
                { "type": "spacer", "data": { "height": 0 } },
                { "type": "spacer" },
            ] }),
        );
        assert_eq!(
            errors(result),
            [
                (
                    "content.1.data.content".to_owned(),
                    vec!["The content field is required.".to_owned()]
                ),
                (
                    "content.1.data.anchor".to_owned(),
                    vec!["The anchor field is required.".to_owned()]
                ),
                (
                    "content.2.data.height".to_owned(),
                    vec!["The height field must be at least 1.".to_owned()]
                ),
                (
                    "content.3.data.height".to_owned(),
                    vec!["The height field is required.".to_owned()]
                ),
            ]
        );
    }

    #[test]
    fn a_block_keeps_its_type_and_only_the_values_of_its_fields() {
        let form = Form::<Post>::new().components((content(),));
        let written = validate(
            &form,
            json!({ "content": [
                { "type": "spacer", "data": { "height": 2, "content": "Intro" }, "id": "a1" },
                heading("Intro"),
            ] }),
        )
        .unwrap();
        assert_eq!(
            Value::Object(written),
            json!({ "content": [
                { "type": "spacer", "data": { "height": 2 } },
                { "type": "heading", "data": { "content": "Intro", "level": "h3" } },
            ] })
        );
    }

    #[test]
    fn a_block_of_no_declared_type_is_invalid() {
        let form = Form::<Post>::new().components((content().required().min_items(1),));
        for block in [
            json!({ "type": "quote", "data": {} }),
            json!({ "data": { "height": 1 } }),
            json!({ "type": "spacer", "data": [1] }),
            json!("spacer"),
        ] {
            assert_eq!(
                errors(validate(&form, json!({ "content": [block] }))),
                [(
                    "content.0".to_owned(),
                    vec!["Item 1 of the content field is invalid.".to_owned()]
                )]
            );
        }
        assert_eq!(errors(validate(&form, json!({ "content": [] })))[0].0, "content");
    }

    #[test]
    fn more_blocks_than_the_field_processes_are_a_413() {
        let form = Form::<Post>::new().components((content(),));
        let blocks = |count: usize| json!({ "content": vec![json!("not a block"); count] });
        let error = validate(&form, blocks(MAX_ITEMS_FOR_PROCESSING + 1)).unwrap_err();
        assert_eq!(error.status().as_u16(), 413);

        let form = Form::<Post>::new().components((content().max_items_for_processing(1),));
        let record = json!({ "content": [heading("A"), heading("B")] });
        assert_eq!(form.format_states(record).unwrap_err().status().as_u16(), 413);

        let form = Form::<Post>::new().components((content().without_max_items_for_processing(),));
        assert!(validate(&form, json!({ "content": vec![heading("A"); 600] })).is_ok());
    }

    #[test]
    fn the_edit_page_formats_each_block_with_its_type_form() {
        let form = Form::<Post>::new().components((Builder::<Post, ContentBlock>::new(Content).block(
            ContentBlock::SPACER,
            |block| {
                block.components((TextInput::new(Spacer::HEIGHT)
                    .format_state(|height| json!(height.as_i64().map(|height| height * 10))),))
            },
        ),));
        assert_eq!(
            form.format_states(json!({ "content": [
                { "type": "spacer", "data": { "height": 2 } },
                { "type": "quote", "data": { "height": 2 } },
            ] }))
            .unwrap(),
            json!({ "content": [
                { "type": "spacer", "data": { "height": 20 } },
                { "type": "quote", "data": { "height": 2 } },
            ] })
        );
    }

    #[test]
    #[should_panic(expected = "the `content` builder declares its `spacer` block twice")]
    fn a_block_can_not_be_declared_twice() {
        let _ = content().block(ContentBlock::SPACER, |block| block);
    }

    #[test]
    #[should_panic(expected = "the `content` field of the `content` builder's `heading` blocks can't be `unique`")]
    fn a_block_field_can_not_be_unique() {
        let _ = Builder::<Post, ContentBlock>::new(Content).block(ContentBlock::HEADING, |block| {
            block.components((TextInput::new(Heading::CONTENT).unique(),))
        });
    }
}
