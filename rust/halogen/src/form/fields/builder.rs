use std::marker::PhantomData;
use std::sync::Arc;

use laravel::db::Json;
use laravel::validation::{InvalidInput, Rule};
use serde_json::{Map, Value};

use super::repeater::{ItemForm, ItemKind, Items, ItemsAre, MAX_ITEMS_FOR_PROCESSING, check_item_form};
use crate::action::Input;
use crate::form::with_attribute;
use crate::form::{Field, FieldAccess, Form, FormSpec, FormValue, Operation, Responsive, RuleKind, Width, field};
use crate::i18n::Label;
use crate::model_column::ModelColumn;
use crate::resource::BoxFuture;
use crate::schema::Alignment;
use crate::{Icon, schema};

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
///     .block(ContentBlock::heading.icon(Icon::Heading2), |block| {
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
/// form, whose expressions read the block's own values, and reports its errors under its path, such
/// as `content.0.data.content`. A block of a type that the builder doesn't declare fails as
/// `content.0`, and one of a type past its [`Block::max_items`] fails as `content`. A list of more
/// than [`MAX_ITEMS_FOR_PROCESSING`] blocks fails with a `413` before any is validated.
///
/// A block's fields are fields like any other, as a repeater item's are: a file upload, a
/// relationship select, whose options the panel serves by the field's path, the list's name, the
/// type of block and the field's name, as `content.story.post_id`, and fields with policies.
///
/// The user drags a block by its handle to move it, or moves it from the keyboard, as screen
/// readers hear, and [`reorderable_with_buttons`](Self::reorderable_with_buttons) adds buttons that
/// move it up and down. [`add_between`](Self::add_between) offers the picker between each two
/// blocks, so that a block goes where it belongs.
pub struct Builder<M, E> {
    spec: BuilderSpec,
    model: PhantomData<fn() -> (M, E)>,
}

struct BuilderSpec {
    field: Field,
    blocks: Vec<BlockForm>,
    max_items_for_processing: Option<usize>,
    min_items: Option<u32>,
    max_items: Option<u32>,
    add_action_label: Option<Label>,
    add_action_alignment: Option<Alignment>,
    add_between: bool,
    without_adding: bool,
    without_deleting: bool,
    without_reordering: bool,
    reorderable_with_buttons: bool,
    requires_delete_confirmation: bool,
    cloneable: bool,
    collapsible: bool,
    collapsed: bool,
    block_picker_columns: Option<Responsive<u8>>,
    block_picker_width: Option<Width>,
    searchable: bool,
    without_block_numbers: bool,
    without_block_label_truncation: bool,
    block_icons: bool,
    block_previews: bool,
}

impl<M, E> std::fmt::Debug for Builder<M, E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Builder")
            .field("max_items_for_processing", &self.spec.max_items_for_processing)
            .field("min_items", &self.spec.min_items)
            .field("max_items", &self.spec.max_items)
            .field("add_action_label", &self.spec.add_action_label)
            .field("add_between", &self.spec.add_between)
            .field("without_adding", &self.spec.without_adding)
            .field("without_deleting", &self.spec.without_deleting)
            .field("without_reordering", &self.spec.without_reordering)
            .field("reorderable_with_buttons", &self.spec.reorderable_with_buttons)
            .field("requires_delete_confirmation", &self.spec.requires_delete_confirmation)
            .field("cloneable", &self.spec.cloneable)
            .field("collapsible", &self.spec.collapsible)
            .field("collapsed", &self.spec.collapsed)
            .field("searchable", &self.spec.searchable)
            .field("without_block_numbers", &self.spec.without_block_numbers)
            .field(
                "without_block_label_truncation",
                &self.spec.without_block_label_truncation,
            )
            .field("block_icons", &self.spec.block_icons)
            .field("block_previews", &self.spec.block_previews)
            .finish_non_exhaustive()
    }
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
        let mut builder = Self {
            spec: BuilderSpec {
                field,
                blocks: Vec::new(),
                max_items_for_processing: Some(MAX_ITEMS_FOR_PROCESSING),
                min_items: None,
                max_items: None,
                add_action_label: None,
                add_action_alignment: None,
                add_between: false,
                without_adding: false,
                without_deleting: false,
                without_reordering: false,
                reorderable_with_buttons: false,
                requires_delete_confirmation: false,
                cloneable: false,
                collapsible: false,
                collapsed: false,
                block_picker_columns: None,
                block_picker_width: None,
                searchable: false,
                without_block_numbers: false,
                without_block_label_truncation: false,
                block_icons: false,
                block_previews: false,
            },
            model: PhantomData,
        };
        builder.spec.settle_items();
        builder
    }

    /// Declares the type of block `block`, whose `data` fills the form that `build` makes from an
    /// empty form of one column, as in `block(ContentBlock::heading, |block| block.components((..)))`.
    /// The picker offers the types in the order they are declared, those of a
    /// [`group`](Block::group) under its heading.
    ///
    /// # Panics
    ///
    /// When the builder declares `block` already, or when a field of its form can't be an item's
    /// (see [`Repeater::schema`](crate::form::Repeater::schema)), so that the panel fails to boot.
    #[track_caller]
    pub fn block<B>(mut self, block: Block<E, B>, build: impl FnOnce(Form<B>) -> Form<B>) -> Self
    where
        B: Input + FormValue<Input = B> + 'static,
    {
        let name = self.spec.field.name();
        assert!(
            self.spec.blocks.iter().all(|declared| declared.name != block.name),
            "the `{name}` builder declares its `{}` block twice",
            block.name
        );
        let form = FormSpec::from(build(Form::new().columns(1)));
        check_item_form(
            &form,
            &format!("`{name}` builder's `{}` blocks", block.name),
            ItemsAre::Values,
        );
        self.spec.blocks.push(BlockForm {
            name: block.name,
            label: block.custom_label.unwrap_or_else(|| block.label.into()),
            icon: block.icon,
            group: block.group,
            max_items: block.max_items,
            form: Arc::new(form),
        });
        self.spec.settle_items();
        self
    }
}

impl<M, E> Builder<M, E> {
    /// Requires at least `count` blocks, with the `min_items` rule.
    pub fn min_items(mut self, count: u32) -> Self {
        self.spec.min_items = Some(count);
        self.spec.field.rules_mut().add_with_keyword(
            RuleKind::MinItems,
            Rule::min_items(count as usize),
            "minItems",
            count.into(),
        );
        self
    }

    /// Allows at most `count` blocks, with the `max_items` rule. The renderer stops offering to add
    /// one once there are `count`.
    pub fn max_items(mut self, count: u32) -> Self {
        self.spec.max_items = Some(count);
        self.spec.field.rules_mut().add_with_keyword(
            RuleKind::MaxItems,
            Rule::max_items(count as usize),
            "maxItems",
            count.into(),
        );
        self
    }

    /// Sets how many blocks the field processes, rather than [`MAX_ITEMS_FOR_PROCESSING`].
    pub fn max_items_for_processing(mut self, items: usize) -> Self {
        self.spec.max_items_for_processing = Some(items);
        self.spec.settle_items();
        self
    }

    /// Processes every block, however many there are.
    pub fn without_max_items_for_processing(mut self) -> Self {
        self.spec.max_items_for_processing = None;
        self.spec.settle_items();
        self
    }

    /// Labels the button that adds a block with `label`, rather than "Add to" and the field's label.
    pub fn add_action_label(mut self, label: impl Into<Label>) -> Self {
        self.spec.add_action_label = Some(label.into());
        self
    }

    /// Places the button that adds a block under the list at `alignment`, rather than at its start.
    pub fn add_action_alignment(mut self, alignment: Alignment) -> Self {
        self.spec.add_action_alignment = Some(alignment);
        self
    }

    /// Offers the picker between each two blocks, which adds the block picked there, rather than at
    /// the end alone.
    pub fn add_between(mut self) -> Self {
        self.spec.add_between = true;
        self
    }

    /// Keeps the user from adding blocks. `max_items` still validates what a save submits.
    pub fn without_adding(mut self) -> Self {
        self.spec.without_adding = true;
        self
    }

    /// Keeps the user from deleting blocks. `min_items` still validates what a save submits.
    pub fn without_deleting(mut self) -> Self {
        self.spec.without_deleting = true;
        self
    }

    /// Keeps the user from moving blocks, which they can by default: by dragging a block's handle,
    /// or from the keyboard, with Space on the handle, the arrow keys and Space again.
    pub fn without_reordering(mut self) -> Self {
        self.spec.without_reordering = true;
        self
    }

    /// Adds buttons that move each block up and down, beside its handle.
    pub fn reorderable_with_buttons(mut self) -> Self {
        self.spec.without_reordering = false;
        self.spec.reorderable_with_buttons = true;
        self
    }

    /// Asks the user to confirm before a block is deleted, as for blocks that take long to fill in.
    pub fn requires_delete_confirmation(mut self) -> Self {
        self.spec.requires_delete_confirmation = true;
        self
    }

    /// Lets the user add a copy of a block after it.
    pub fn cloneable(mut self) -> Self {
        self.spec.cloneable = true;
        self
    }

    /// Lets the user collapse each block. Blocks start expanded.
    pub fn collapsible(mut self) -> Self {
        self.spec.collapsible = true;
        self
    }

    /// Makes the blocks collapsible and starts them collapsed. A block expands when one of its
    /// fields has an error.
    pub fn collapsed(mut self) -> Self {
        self.spec.collapsible = true;
        self.spec.collapsed = true;
        self
    }

    /// Lays the picker's types of block out in `columns`, as in `block_picker_columns(2)`, rather
    /// than one under another. Groups stay whole, each in one column.
    pub fn block_picker_columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.spec.block_picker_columns = Some(columns.into().into_responsive());
        self
    }

    /// Lets the picker grow as wide as `width`, for its columns.
    pub fn block_picker_width(mut self, width: Width) -> Self {
        self.spec.block_picker_width = Some(width);
        self
    }

    /// Lets the user filter the picker's types of block by label as they type, for a builder of
    /// many types. The browser filters them; no request is made.
    pub fn searchable(mut self) -> Self {
        self.spec.searchable = true;
        self
    }

    /// Leaves each block's position out of its heading, which shows its type's label alone.
    pub fn without_block_numbers(mut self) -> Self {
        self.spec.without_block_numbers = true;
        self
    }

    /// Wraps a long heading of a block onto more lines, rather than cutting it to one.
    pub fn without_block_label_truncation(mut self) -> Self {
        self.spec.without_block_label_truncation = true;
        self
    }

    /// Shows each block's type's icon in its heading, beside its label, as the picker does.
    pub fn block_icons(mut self) -> Self {
        self.spec.block_icons = true;
        self
    }

    /// Shows each block's values as a View page would, rather than its form, which opens once the
    /// user edits the block: a compact list of long blocks, which reads as the issue or the page
    /// that they make.
    pub fn block_previews(mut self) -> Self {
        self.spec.block_previews = true;
        self
    }
}

impl BuilderSpec {
    fn settle_items(&mut self) {
        let blocks = BlockForms(self.blocks.clone());
        self.field
            .set_items(Items::new(Arc::new(blocks), self.max_items_for_processing));
    }

    fn to_builtin(&self) -> schema::Builder {
        schema::Builder {
            field: self.field.base(),
            blocks: self.blocks.iter().map(BlockForm::to_schema).collect(),
            min_items: self.min_items,
            max_items: self.max_items,
            add_action_label: self.add_action_label.as_ref().map(Label::text),
            add_action_alignment: self.add_action_alignment,
            add_between: self.add_between,
            without_adding: self.without_adding,
            without_deleting: self.without_deleting,
            without_reordering: self.without_reordering,
            reorderable_with_buttons: self.reorderable_with_buttons,
            requires_delete_confirmation: self.requires_delete_confirmation,
            cloneable: self.cloneable,
            collapsible: self.collapsible,
            collapsed: self.collapsed,
            block_picker_columns: self.block_picker_columns,
            block_picker_width: self.block_picker_width,
            searchable: self.searchable,
            without_block_numbers: self.without_block_numbers,
            without_block_label_truncation: self.without_block_label_truncation,
            block_icons: self.block_icons,
            block_previews: self.block_previews,
        }
    }
}

field!(Builder<E>, BuilderSpec);

/// A type of block of the enum `E`, whose blocks hold a `B`: the typed key of a variant, which
/// `#[derive(halogen::Blocks)]` declares, as `ContentBlock::heading` for `Heading(HeadingBlock)`, and
/// which [`Builder::block`] takes, with what the picker shows of it, as in
/// `ContentBlock::sponsor.icon(Icon::Megaphone).max_items(1)`.
pub struct Block<E, B> {
    name: &'static str,
    label: &'static str,
    custom_label: Option<Label>,
    icon: Option<Icon>,
    group: Option<Label>,
    max_items: Option<u32>,
    types: PhantomData<fn() -> (E, B)>,
}

impl<E, B> std::fmt::Debug for Block<E, B> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Block")
            .field("name", &self.name)
            .field("label", &self.label)
            .field("custom_label", &self.custom_label)
            .field("group", &self.group)
            .field("max_items", &self.max_items)
            .finish_non_exhaustive()
    }
}

impl<E, B> Block<E, B> {
    /// The block whose blocks carry the type `name`, the variant's tag, labelled `label` where the
    /// renderer offers it.
    pub const fn new(name: &'static str, label: &'static str) -> Self {
        Self {
            name,
            label,
            custom_label: None,
            icon: None,
            group: None,
            max_items: None,
            types: PhantomData,
        }
    }

    pub(crate) const fn name(&self) -> &'static str {
        self.name
    }

    /// Names the block `label`, words or a catalog's key, in the picker, on its items and in its
    /// errors, rather than the variant's label.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.custom_label = Some(label.into());
        self
    }

    /// Shows `icon` beside the block's label in the picker, and with
    /// [`Builder::block_icons`], on its items.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Offers the block under the heading `group`, words or a catalog's key, in the picker, after
    /// the blocks of no group, with the other blocks of that group, in the order the groups are
    /// first named.
    pub fn group(mut self, group: impl Into<Label>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Takes at most `count` blocks of this type: the picker stops offering it once the list holds
    /// `count`, and a save with more fails on the list.
    pub fn max_items(mut self, count: u32) -> Self {
        self.max_items = Some(count);
        self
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

#[derive(Clone)]
struct BlockForm {
    name: &'static str,
    label: Label,
    icon: Option<Icon>,
    group: Option<Label>,
    max_items: Option<u32>,
    form: Arc<FormSpec>,
}

impl BlockForm {
    fn to_schema(&self) -> schema::BuilderBlock {
        let form = self.form.to_schema();
        schema::BuilderBlock {
            name: self.name.into(),
            label: self.label.text(),
            icon: self.icon,
            group: self.group.as_ref().map(Label::text),
            max_items: self.max_items,
            columns: form.columns,
            children: form.components,
        }
    }
}

struct BlockForms(Vec<BlockForm>);

impl ItemForm for BlockForms {
    fn kinds(&self) -> Vec<ItemKind<'_>> {
        self.0
            .iter()
            .map(|block| ItemKind {
                block: Some(block.name),
                form: &block.form,
            })
            .collect()
    }

    fn kind_of(&self, item: &Map<String, Value>) -> Option<ItemKind<'_>> {
        let name = item.get("type")?.as_str()?;
        self.kinds().into_iter().find(|kind| kind.block == Some(name))
    }

    fn values_key(&self) -> Option<&'static str> {
        Some("data")
    }

    /// Validates the block's `data` with its type's form, reporting its errors under `data`. A block
    /// without `data` fills its form with no values, and one of no declared type, or whose `data`
    /// isn't an object, isn't a block.
    fn validate<'a>(
        &'a self,
        operation: Operation,
        mut item: Map<String, Value>,
        path: &'a str,
        access: &'a FieldAccess,
        errors: &'a mut InvalidInput,
    ) -> BoxFuture<'a, Option<Map<String, Value>>> {
        Box::pin(async move {
            let Some(kind) = self.kind_of(&item) else {
                return Ok(None);
            };
            let data = match item.remove("data") {
                None | Some(Value::Null) => Map::new(),
                Some(Value::Object(data)) => data,
                Some(_) => return Ok(None),
            };
            let data = kind
                .form
                .validate_item(operation, data, &format!("{path}.data"), access, errors)
                .await?;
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
        if let (Some(kind), Some(data)) = (self.kind_of(&item), item.get("data")) {
            let data = kind.form.format_states(data.clone())?;
            item.insert("data".into(), data);
        }
        Ok(Value::Object(item))
    }

    /// The error of a list that holds more blocks of a type than its `max_items`.
    fn check_list(&self, items: &[Value], field: &Field, errors: &mut InvalidInput, wording: &crate::form::Wording) {
        let attribute = field.field_rules().attribute(&field.label());
        for block in &self.0 {
            let Some(max) = block.max_items else {
                continue;
            };
            let of_type = |item: &&Value| item.get("type").and_then(Value::as_str) == Some(block.name);
            if items.iter().filter(of_type).count() > max as usize {
                let message = with_attribute(
                    &wording.count_message("validation.max_blocks", u64::from(max)),
                    &attribute,
                )
                .replace(":max", &max.to_string())
                .replace(":label", &block.label.text());
                errors.add(field.name(), message);
            }
        }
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
    use crate::form::{FileUpload, FormComponentSpec, Select, TextInput, field};
    use crate::model_column::fixtures::Post;

    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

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
        #[serde(default)]
        image: Option<String>,
    }

    impl Spacer {
        const HEIGHT: InputField<Self, i64> = InputField::new("height");
        const IMAGE: InputField<Self, Option<String>> = InputField::new("image");
    }

    macro_rules! input {
        ($($ty:ident),*) => {$(
            impl Input for $ty {}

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
        ready(form.spec.validate(Operation::Create, input, None, |_| -> Rule {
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
        let schema = serde_json::to_value(builder.spec.to_schema()).unwrap();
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
                &schema["withoutDeleting"],
                &schema["cloneable"],
                &schema["collapsible"],
                &schema["collapsed"]
            ),
            (&json!(true), &json!(true), &json!(true), &json!(true))
        );
        let blocks = schema["blocks"].as_array().unwrap();
        assert_eq!(
            blocks
                .iter()
                .map(|block| (&block["name"], &block["label"], &block["columns"]))
                .collect::<Vec<_>>(),
            [
                (&json!("heading"), &json!("Heading"), &json!({ "default": 1, "md": 2 })),
                (&json!("spacer"), &json!("Spacer"), &json!({ "default": 1 })),
            ]
        );
        assert_eq!(
            blocks[0]["children"][2]["requiredWhen"],
            json!({ "op": "eq", "field": "level", "value": "h2" })
        );
    }

    #[test]
    fn its_ordering_and_adding_options_reach_the_schema() {
        let builder = content()
            .add_action_alignment(Alignment::Center)
            .add_between()
            .reorderable_with_buttons()
            .requires_delete_confirmation()
            .without_block_label_truncation();
        let schema = serde_json::to_value(builder.spec.to_schema()).unwrap();
        assert_eq!(
            (&schema["addActionAlignment"], &schema["addBetween"]),
            (&json!("center"), &json!(true))
        );
        assert_eq!(
            (
                &schema["reorderableWithButtons"],
                &schema["requiresDeleteConfirmation"],
                &schema["withoutBlockLabelTruncation"]
            ),
            (&json!(true), &json!(true), &json!(true))
        );
        let plain = serde_json::to_value(content().spec.to_schema()).unwrap();
        for key in [
            "addActionAlignment",
            "addBetween",
            "reorderableWithButtons",
            "withoutBlockLabelTruncation",
        ] {
            assert!(plain.get(key).is_none(), "{key}");
        }
    }

    #[test]
    fn the_picker_and_each_block_show_what_the_builder_tells() {
        let builder = Builder::<Post, ContentBlock>::new(Content)
            .block(
                ContentBlock::HEADING.label("Title").icon(Icon::Heading2).group("Text"),
                |block| block,
            )
            .block(ContentBlock::SPACER.max_items(2), |block| block)
            .block_picker_columns(2)
            .block_picker_width(Width::TwoExtraLarge)
            .searchable()
            .without_block_numbers()
            .block_icons()
            .block_previews();
        let schema = serde_json::to_value(builder.spec.to_schema()).unwrap();
        assert_eq!(
            (
                &schema["blocks"][0]["label"],
                &schema["blocks"][0]["icon"],
                &schema["blocks"][0]["group"]
            ),
            (&json!("Title"), &json!("heading-2"), &json!("Text"))
        );
        assert_eq!(schema["blocks"][1]["maxItems"], json!(2));
        assert_eq!(
            (
                &schema["blockPickerColumns"],
                &schema["blockPickerWidth"],
                &schema["searchable"],
                &schema["withoutBlockNumbers"],
                &schema["blockIcons"],
                &schema["blockPreviews"],
            ),
            (
                &json!({ "default": 1, "md": 2 }),
                &json!("2xl"),
                &json!(true),
                &json!(true),
                &json!(true),
                &json!(true)
            )
        );
    }

    #[test]
    fn a_blocks_label_and_group_may_be_a_catalogs_keys() {
        let builder = Builder::<Post, ContentBlock>::new(Content).block(
            ContentBlock::HEADING
                .label(crate::i18n::TestCatalog::Calendar)
                .group(crate::i18n::TestCatalog::Calendar),
            |block| block,
        );
        let schema = serde_json::to_value(builder.spec.to_schema()).unwrap();
        assert_eq!(schema["blocks"][0]["label"], json!("Calendar"));
        assert_eq!(schema["blocks"][0]["group"], json!("Calendar"));
    }

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = application)]
    fn a_blocks_fields_resolve_in_the_requests_locale(_app: laravel::Application) {
        use crate::i18n::TestCatalog;

        let builder = Builder::<Post, ContentBlock>::new(Content).block(
            ContentBlock::HEADING.label(TestCatalog::Calendar).icon(Icon::Calendar),
            |block| {
                block.components((TextInput::new(Heading::CONTENT)
                    .label(TestCatalog::Calendar)
                    .placeholder(TestCatalog::Calendar),))
            },
        );
        let shown = || {
            let schema = serde_json::to_value(builder.spec.to_schema()).unwrap();
            let block = &schema["blocks"][0];
            let field = &block["children"][0];
            [&block["label"], &field["label"], &field["placeholder"]].map(|text| text.as_str().unwrap().to_owned())
        };
        assert_eq!(shown(), ["Calendar"; 3]);
        crate::i18n::set_locale("vi");
        assert_eq!(shown(), ["Lịch"; 3]);
    }

    #[test]
    fn a_block_type_past_its_most_fails_the_list() {
        let form = Form::<Post>::new().components((Builder::<Post, ContentBlock>::new(Content)
            .block(ContentBlock::HEADING.max_items(1), |block| {
                block.components((TextInput::new(Heading::CONTENT),))
            })
            .block(ContentBlock::SPACER, |block| block),));
        assert!(
            validate(
                &form,
                json!({ "content": [heading("A"), { "type": "spacer" }, { "type": "spacer" }] })
            )
            .is_ok()
        );
        assert_eq!(
            errors(validate(&form, json!({ "content": [heading("A"), heading("B")] }))),
            [(
                "content".to_owned(),
                vec!["The content field holds at most 1 Heading block.".to_owned()]
            )]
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
        assert_eq!(form.spec.format_states(record).unwrap_err().status().as_u16(), 413);

        let form = Form::<Post>::new().components((content().without_max_items_for_processing(),));
        assert!(validate(&form, json!({ "content": vec![heading("A"); 600] })).is_ok());
    }

    #[test]
    fn the_edit_page_formats_each_block_with_its_type_form() {
        let form = Form::<Post>::new().components((Builder::<Post, ContentBlock>::new(Content).block(
            ContentBlock::SPACER,
            |block| {
                block.components((TextInput::new(Spacer::HEIGHT)
                    .format_state_with(|height| json!(height.as_i64().map(|height| height * 10))),))
            },
        ),));
        assert_eq!(
            form.spec
                .format_states(json!({ "content": [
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
    fn a_block_field_is_found_by_the_lists_name_the_blocks_type_and_its_name() {
        let form = Form::<Post>::new().components((Builder::<Post, ContentBlock>::new(Content)
            .block(ContentBlock::HEADING, |block| {
                block.components((TextInput::new(Heading::CONTENT),))
            })
            .block(ContentBlock::SPACER, |block| {
                block.components((FileUpload::new(Spacer::IMAGE).image(),))
            }),));
        let fields: Vec<&Field> = form.fields().collect();
        let access = FieldAccess::default();
        let located = |path| super::super::repeater::located(fields.iter().copied(), &access, path);
        assert!(located("content.spacer.image").is_some_and(|(field, _)| field.upload().is_some()));
        assert!(located("content.heading.content").is_some());
        for missing in ["content.image", "content.heading.image", "content.quote.image"] {
            assert!(located(missing).is_none(), "{missing}");
        }
    }

    async fn fill_anchor(state: &mut crate::form::FormState<Heading>, _: &()) -> laravel::Result<()> {
        let content = state.get(Heading::CONTENT).unwrap_or_default();
        state.set(Heading::ANCHOR, Some(content.to_lowercase()));
        Ok(())
    }

    #[test]
    fn a_blocks_live_field_sets_the_blocks_own_fields_under_its_data() {
        let form = Form::<Post>::new().components((Builder::new(Content)
            .block(ContentBlock::HEADING, |block| {
                block.components((
                    TextInput::new(Heading::CONTENT).after_state_updated(fill_anchor),
                    TextInput::new(Heading::ANCHOR),
                ))
            })
            .block(ContentBlock::SPACER, |block| {
                block.components((TextInput::new(Spacer::HEIGHT),))
            }),));
        let fields: Vec<&Field> = form.fields().collect();
        let Value::Object(input) = json!({
            "content": [
                { "type": "spacer", "data": { "height": 2 } },
                { "type": "heading", "data": { "content": "Intro" } },
            ],
        }) else {
            unreachable!()
        };
        let update = |path| {
            ready(crate::form::update_state(
                &fields,
                &FieldAccess::default(),
                Operation::Create,
                path,
                input.clone(),
                &(),
            ))
        };
        assert_eq!(
            serde_json::to_value(update("content.1.data.content").unwrap()).unwrap(),
            json!({ "state": { "content.1.data.anchor": "intro" } })
        );
        for missing in ["content.0.data.content", "content.1.content", "content.1.data.anchor"] {
            assert_eq!(update(missing).unwrap_err().status(), 404, "{missing}");
        }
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

    impl Heading {
        fn posts(&self) -> Vec<Post> {
            Vec::new()
        }
    }

    impl<R: Fn(&Heading) -> Vec<Post>> crate::HasRelation<R> for Heading {
        type Related = Post;
    }

    #[test]
    #[should_panic(
        expected = "the `posts` field of the `content` builder's `heading` blocks can't be a has-many repeater: only a \
                    form's own fields or a has-many repeater's items can"
    )]
    fn a_block_repeats_no_related_records() {
        let posts = crate::form::Repeater::has_many(Heading::posts)
            .schema(|post| post.components((TextInput::new(Post::TITLE),)));
        let _ = Builder::<Post, ContentBlock>::new(Content)
            .block(ContentBlock::HEADING, |block| block.components((posts,)));
    }

    fn levels(search: String) -> impl Future<Output = laravel::Result<Vec<(&'static str, &'static str)>>> {
        let found = ["h2", "h3"]
            .into_iter()
            .filter(|level| level.contains(&search))
            .map(|level| (level, level))
            .collect();
        async move { Ok(found) }
    }

    fn level_label(level: String) -> impl Future<Output = laravel::Result<Option<String>>> {
        let known = ["h2", "h3"].contains(&level.as_str());
        async move { Ok(known.then(|| format!("Heading {}", &level[1..]))) }
    }

    #[test]
    fn a_blocks_search_results_select_finds_labels_and_checks_its_choices() {
        use crate::form::{item_search_result_labels, located, search_results};

        let form = Form::<Post>::new().components((Builder::<Post, ContentBlock>::new(Content).block(
            ContentBlock::HEADING,
            |block| {
                block.components((
                    TextInput::new(Heading::CONTENT),
                    Select::new(Heading::LEVEL)
                        .search_results_with(levels)
                        .option_label_with(level_label),
                ))
            },
        ),));
        let access = FieldAccess::default();
        let (select, locked) = located(form.fields(), &access, "content.heading.level").expect("the block's select");
        assert!(!locked);
        let found = ready(search_results(select, "3")).unwrap().unwrap();
        let values: Vec<_> = found.iter().map(|option| option.value.as_str()).collect();
        assert_eq!(values, ["h3"]);

        let Value::Object(content) = json!({ "content": [heading("Intro"), heading("Usage")] }) else {
            unreachable!()
        };
        assert_eq!(
            ready(item_search_result_labels(form.fields(), &content)).unwrap(),
            [(
                "content.heading.level".to_owned(),
                json!([{ "value": "h3", "label": "Heading 3" }]),
            )]
        );

        let Value::Object(chosen) = json!({ "content": [
            heading("Intro"),
            { "type": "heading", "data": { "content": "Usage", "level": "h9" } },
        ] }) else {
            unreachable!()
        };
        let error =
            ready(form.spec.check_search_results(Operation::Create, &chosen, None)).expect_err("an unlabelled level");
        let invalid = error.downcast_ref::<InvalidInput>().expect("field errors");
        assert_eq!(invalid.errors().keys().collect::<Vec<_>>(), ["content.1.data.level"]);
    }
}
