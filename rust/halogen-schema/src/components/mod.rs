use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(doc)]
use crate::Form;
use crate::{Column, Component};

macro_rules! builtin {
    ($ty:ident) => {
        impl From<$ty> for $crate::BuiltinComponent {
            fn from(component: $ty) -> Self {
                Self::$ty(component)
            }
        }

        impl From<$ty> for $crate::Component {
            fn from(component: $ty) -> Self {
                $crate::BuiltinComponent::$ty(component).into()
            }
        }
    };
}

macro_rules! builtin_column {
    ($ty:ident) => {
        impl From<$ty> for $crate::BuiltinColumn {
            fn from(column: $ty) -> Self {
                Self::$ty(column)
            }
        }

        impl From<$ty> for $crate::Column {
            fn from(column: $ty) -> Self {
                $crate::BuiltinColumn::$ty(column).into()
            }
        }
    };
}

mod actions;
mod ai_access;
mod alignment;
mod builder;
mod callout;
mod checkbox;
mod checkbox_column;
mod checkbox_list;
mod code_editor;
mod code_entry;
mod color_column;
mod color_entry;
mod color_picker;
mod column;
mod custom;
mod date_range_picker;
mod date_time_picker;
mod empty_state;
mod entry;
mod field;
mod fieldset;
mod file_entry;
mod file_upload;
mod flex;
mod fused_group;
mod grid;
mod group;
mod hidden;
mod icon;
mod icon_column;
mod icon_entry;
mod icon_picker;
mod image;
mod image_column;
mod image_entry;
pub(crate) mod key_binding;
mod key_value;
mod key_value_entry;
mod markdown_editor;
mod one_time_code_input;
mod panel_user;
mod phone_input;
mod progress;
mod radio;
mod repeatable_entry;
mod repeater;
mod responsive;
mod rich_editor;
mod section;
mod select;
mod select_column;
mod slider;
mod sparkline;
mod table;
mod tabs;
mod tags_input;
mod text;
mod text_column;
mod text_entry;
mod text_input;
mod text_input_column;
mod textarea;
mod time_picker;
mod toggle;
mod toggle_buttons;
mod toggle_column;
mod tree_select;
mod unordered_list;
mod widget;
mod wizard;

pub use actions::Actions;
pub use ai_access::AiAccess;
pub use alignment::Alignment;
pub use builder::{Builder, BuilderBlock};
pub use callout::Callout;
pub use checkbox::Checkbox;
pub use checkbox_column::CheckboxColumn;
pub use checkbox_list::{CheckboxList, CheckboxListOptions, GridDirection};
pub use code_editor::{CodeEditor, Language};
pub use code_entry::CodeEntry;
pub use color_column::ColorColumn;
pub use color_entry::ColorEntry;
pub use color_picker::{ColorFormat, ColorPicker};
pub use column::{CELL_STATES, CardRole, CellState, ColumnBase, ValueColor, ValueLabel};
pub use custom::{Custom, CustomColumn, CustomEntry, CustomField, CustomFieldUpload, CustomFilter, CustomLayout};
pub use date_range_picker::DateRangePicker;
pub use date_time_picker::DateTimePicker;
pub use empty_state::EmptyState;
pub use entry::{EntryAction, EntryBase, EntryState, EntryStates};
pub use field::{ColumnSpan, Derive, DeriveFrom, FieldBase, FieldSlot, FormAction, FormTransform, LiveField};
pub use fieldset::Fieldset;
pub use file_entry::FileEntry;
pub use file_upload::{AspectRatio, FileUpload, ImageDimensions, PanelLayout};
pub use flex::Flex;
pub use fused_group::FusedGroup;
pub use grid::Grid;
pub use group::{Group, LayoutRelationship, Visibility};
pub use hidden::Hidden;
pub use icon_column::{IconColumn, IconSize, ValueIcon};
pub use icon_entry::IconEntry;
pub use icon_picker::{IconOptions, IconPicker};
pub use image_column::ImageColumn;
pub use image_entry::ImageEntry;
pub use key_binding::{Key, KeyBinding, KeyBindingError};
pub use key_value::KeyValue;
pub use key_value_entry::KeyValueEntry;
pub use markdown_editor::{MarkdownEditor, MarkdownEditorTool};
pub use one_time_code_input::OneTimeCodeInput;
pub use panel_user::PanelUser;
pub use phone_input::{PhoneFormat, PhoneInput};
pub use progress::{ProgressColumn, ProgressEntry, ProgressThreshold, StatProgress};
pub use radio::Radio;
pub use repeatable_entry::{RepeatableEntry, RepeatableEntryColumn};
pub use repeater::{Repeater, RepeaterColumn};
pub use responsive::{COLUMN_FLOOR_REM, Columns, ContainerSize, Responsive};
pub use rich_editor::{
    CollaborationAccepted, CollaborationSync, CollaborationUpdate, CollaborationUpdated, MergeTag, RichEditor,
    RichEditorBlock, RichEditorBlockForm, RichEditorBlockPreview, RichEditorTool, RichEditorToolbarItem, TextColor,
    ToolbarButtonGroup,
};
pub use section::{Section, SectionAction, SectionFooterAction, SectionHeaderAction};
pub use select::{
    CodeKind, OptionForm, OptionGroup, OptionModals, OptionsFrom, OptionsSource, Relationship, Select, SelectOption,
    SelectPosition, SelectTable,
};
pub use select_column::SelectColumn;
pub use slider::Slider;
pub use sparkline::{SparklineColumn, SparklineEntry};
pub use table::{
    ColumnGroup, ColumnLayout, EmptyStateComponent, LAYOUT_COLOR, RECORD_COLOR, RecordClick, VerticalAlignment,
};
pub use tabs::{Tab, Tabs};
pub use tags_input::{SplitKey, TagsInput};
pub use text_column::{
    DateFormat, DateStyle, FontFamily, FontWeight, NumberFormat, Summarizer, SummaryKind, TextColumn, TextSize,
};
pub use text_entry::TextEntry;
pub use text_input::{Autocapitalize, Autocomplete, InputMode, Mask, TextInput, TextInputType};
pub use text_input_column::TextInputColumn;
pub use textarea::Textarea;
pub use time_picker::TimePicker;
pub use toggle::Toggle;
pub use toggle_buttons::ToggleButtons;
pub use toggle_column::ToggleColumn;
pub use tree_select::TreeSelect;
pub use widget::{
    Chart, ChartDataset, ChartFilter, ChartFilterOption, ChartPoint, ChartType, Curve, Dashboard, DashboardLayout,
    DashboardLayoutWidget, DashboardLayoutWrite, FormattedValue, Interval, Stat, StatComparison, StatRange,
    StatRangeError, StatsOverview, TableWidgetData, ValueFormat, Widget, WidgetEmptyState, WidgetFailure, WidgetLink,
};
pub use wizard::{Step, Wizard};

/// The static content that a form shows among its components, which writes nothing: Filament's primes.
pub mod prime {
    pub use super::icon::Icon;
    pub use super::image::Image;
    pub use super::text::Text;
    pub use super::unordered_list::UnorderedList;
}

#[cfg(test)]
pub(crate) use entry::entry;
#[cfg(test)]
pub(crate) use field::field;

/// A component that Halogen ships, with typed props. It converts into the open [`Component`] that a
/// [`Form`] carries, and the renderer tells built-ins apart by their `component`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "component")]
pub enum BuiltinComponent {
    /// A [`TextInput`].
    TextInput(TextInput),
    /// A [`Textarea`].
    Textarea(Textarea),
    /// A [`Select`].
    Select(Select),
    /// A [`Toggle`].
    Toggle(Toggle),
    /// A [`DateTimePicker`].
    DateTimePicker(DateTimePicker),
    /// A [`Checkbox`].
    Checkbox(Checkbox),
    /// A [`Radio`].
    Radio(Radio),
    /// A [`Hidden`].
    Hidden(Hidden),
    /// A [`TextEntry`].
    TextEntry(TextEntry),
    /// A [`Section`].
    Section(Section),
    /// A [`Grid`].
    Grid(Grid),
    /// A [`ToggleButtons`].
    ToggleButtons(ToggleButtons),
    /// A [`TagsInput`].
    TagsInput(TagsInput),
    /// A [`KeyValue`].
    KeyValue(KeyValue),
    /// A [`ColorPicker`].
    ColorPicker(ColorPicker),
    /// An [`IconPicker`].
    IconPicker(IconPicker),
    /// A [`PhoneInput`].
    PhoneInput(PhoneInput),
    /// A [`TimePicker`].
    TimePicker(TimePicker),
    /// A [`CheckboxList`].
    CheckboxList(CheckboxList),
    /// A [`Fieldset`].
    Fieldset(Fieldset),
    /// A [`Group`].
    Group(Group),
    /// A [`Callout`].
    Callout(Callout),
    /// A [`Tabs`].
    Tabs(Tabs),
    /// A [`Tab`].
    Tab(Tab),
    /// A [`Wizard`].
    Wizard(Wizard),
    /// A [`Step`].
    Step(Step),
    /// A [`FileUpload`].
    FileUpload(FileUpload),
    /// A [`IconEntry`].
    IconEntry(IconEntry),
    /// A [`KeyValueEntry`].
    KeyValueEntry(KeyValueEntry),
    /// A [`ImageEntry`].
    ImageEntry(ImageEntry),
    /// A [`RepeatableEntry`].
    RepeatableEntry(RepeatableEntry),
    /// A [`RichEditor`].
    RichEditor(RichEditor),
    /// A [`MarkdownEditor`].
    MarkdownEditor(MarkdownEditor),
    /// A [`Repeater`].
    Repeater(Repeater),
    /// A [`Builder`].
    Builder(Builder),
    /// An [`Actions`] row.
    Actions(Actions),
    /// A [`DateRangePicker`].
    DateRangePicker(DateRangePicker),
    /// A [`Slider`].
    Slider(Slider),
    /// A [`CodeEditor`].
    CodeEditor(CodeEditor),
    /// A [`Flex`] row.
    Flex(Flex),
    /// A [`FusedGroup`].
    FusedGroup(FusedGroup),
    /// An [`EmptyState`].
    EmptyState(EmptyState),
    /// The place of the user's [`AiAccess`].
    AiAccess(AiAccess),
    /// A [`prime::Text`].
    Text(prime::Text),
    /// A [`prime::Icon`].
    Icon(prime::Icon),
    /// A [`prime::Image`].
    Image(prime::Image),
    /// A [`prime::UnorderedList`].
    UnorderedList(prime::UnorderedList),
    /// A [`TreeSelect`].
    TreeSelect(TreeSelect),
    /// A [`ColorEntry`].
    ColorEntry(ColorEntry),
    /// A [`CodeEntry`].
    CodeEntry(CodeEntry),
    /// A [`OneTimeCodeInput`].
    OneTimeCodeInput(OneTimeCodeInput),
    /// A [`ProgressEntry`].
    ProgressEntry(ProgressEntry),
    /// A [`SparklineEntry`].
    SparklineEntry(SparklineEntry),
    /// A [`FileEntry`].
    FileEntry(FileEntry),
}

impl From<BuiltinComponent> for Component {
    fn from(builtin: BuiltinComponent) -> Self {
        let Ok(Value::Object(mut props)) = serde_json::to_value(builtin) else {
            unreachable!("a built-in serializes to an object with string keys");
        };
        let Some(Value::String(component)) = props.remove("component") else {
            unreachable!("a built-in is tagged with its component");
        };
        Component { component, props }
    }
}

/// A column that Halogen ships, with typed props. It converts into the open [`Column`] that a table
/// carries, and the renderer tells built-ins apart by their `component`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "component")]
#[expect(
    clippy::large_enum_variant,
    reason = "a built-in column only lives until it converts into a `Column`"
)]
pub enum BuiltinColumn {
    /// A [`TextColumn`].
    TextColumn(TextColumn),
    /// An [`IconColumn`].
    IconColumn(IconColumn),
    /// An [`ImageColumn`].
    ImageColumn(ImageColumn),
    /// A [`ColorColumn`].
    ColorColumn(ColorColumn),
    /// A [`ToggleColumn`].
    ToggleColumn(ToggleColumn),
    /// A [`CheckboxColumn`].
    CheckboxColumn(CheckboxColumn),
    /// A [`SelectColumn`].
    SelectColumn(SelectColumn),
    /// A [`TextInputColumn`].
    TextInputColumn(TextInputColumn),
    /// A [`ProgressColumn`].
    ProgressColumn(ProgressColumn),
    /// A [`SparklineColumn`].
    SparklineColumn(SparklineColumn),
}

impl From<BuiltinColumn> for Column {
    fn from(builtin: BuiltinColumn) -> Self {
        let Ok(column) = serde_json::to_value(builtin).and_then(serde_json::from_value) else {
            unreachable!("a built-in column serializes to an object with its component and base props");
        };
        column
    }
}

// `None` is left for the field's absence, so that `#[serde(default, deserialize_with = "present")]` tells absent,
// `null` and a value apart.
pub(crate) fn present<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(deserializer).map(Some)
}

pub(crate) fn is_false(value: &bool) -> bool {
    !value
}

pub(crate) fn is_zero(value: &u64) -> bool {
    *value == 0
}
