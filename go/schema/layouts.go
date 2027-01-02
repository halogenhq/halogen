package schema

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
)

// Visibility is where a component that writes nothing itself, such as a layout, is shown: the
// pages that hide it, and the conditions over the form's values that show or hide it. Its fields
// carry them too, so that a field it hides submits nothing.
type Visibility struct {
	// HiddenOn is the pages that leave the layout out.
	HiddenOn []Operation `json:"hiddenOn,omitzero"`
	// HiddenWhen hides the component while the condition holds.
	HiddenWhen *Expr `json:"hiddenWhen,omitzero"`
	// VisibleWhen shows the component only while the condition holds.
	VisibleWhen *Expr `json:"visibleWhen,omitzero"`
}

// Section is a titled group of components, which the user can collapse when it is `collapsible`.
// Its components are laid out in its own `columns`, or else like the form's.
type Section struct {
	Visibility

	// Aside is whether the heading and the description sit beside the components, from the `3xl`
	// container size up, rather than above them.
	Aside *bool `json:"aside,omitzero"`
	// Children is the fields, entries and layouts inside the section.
	Children []Component `json:"children"`
	// Collapsed is whether a collapsible section starts collapsed.
	Collapsed *bool `json:"collapsed,omitzero"`
	// Collapsible is whether the user can collapse the section.
	Collapsible *bool `json:"collapsible,omitzero"`
	// ColumnOrder is where the section sits in its parent's grid's order: before the others below
	// zero, after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the section spans. It defaults to all of
	// them.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the section starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// Columns is the columns that the section lays its components out in. Without them, it lays them
	// out in its form's or infolist's.
	Columns *Responsive[int] `json:"columns,omitzero"`
	// Compact is whether the section is drawn tighter, as one in a narrow column is.
	Compact *bool `json:"compact,omitzero"`
	// Description is the text under the heading.
	Description *string `json:"description,omitzero"`
	// FooterActions is the actions under a form section's components.
	FooterActions []SectionFooterAction `json:"footerActions,omitzero"`
	// Grow is false when the section keeps the fixed width of an aside in its `Flex` row, rather
	// than taking the room that the row leaves.
	Grow *bool `json:"grow,omitzero"`
	// HeaderActions is the actions in the section's header, beside its heading: a form section's form
	// actions, or those of an infolist section's record actions that the record offers the user.
	HeaderActions []SectionHeaderAction `json:"headerActions,omitzero"`
	// Heading is the section's heading.
	Heading string `json:"heading"`
	// Icon is the icon before the heading.
	Icon Icon `json:"icon,omitzero"`
	// InlineLabel is whether the fields inside put their labels beside their inputs, unless a nested
	// layout says otherwise, from the `sm` container size up.
	InlineLabel *bool `json:"inlineLabel,omitzero"`
	// Lazy is the key of an infolist's lazy section, whose entries' states the View page loads as the
	// prop `lazyEntries.<key>` once the section becomes visible.
	Lazy *string `json:"lazy,omitzero"`
	// PersistCollapsed is whether the browser remembers that the user collapsed or expanded the
	// section, for their next visit.
	PersistCollapsed *bool `json:"persistCollapsed,omitzero"`
	// Secondary is whether the section is drawn with less weight than the others, on the inset
	// surface.
	Secondary *bool `json:"secondary,omitzero"`
}

// SectionAction is a built-in action in a form section's footer.
type SectionAction string

// The values of SectionAction.
const (
	// Saves the section's fields alone, as the edit page's save does, and stays on the edit page.
	SectionActionSaveSection SectionAction = "saveSection"
)

// SectionFooterAction is an action in a form section's footer: the built-in that saves the section
// alone, written as its name, or a form action. It holds one of its fields.
type SectionFooterAction struct {
	Builtin SectionAction
	Form    *FormAction
}

// MarshalJSONTo writes the form action, or the built-in's name.
func (a SectionFooterAction) MarshalJSONTo(enc *jsontext.Encoder) error {
	switch {
	case a.Form != nil:
		return json.MarshalEncode(enc, a.Form)
	case a.Builtin != "":
		return enc.WriteToken(jsontext.String(string(a.Builtin)))
	default:
		return errEmptyUnion
	}
}

// UnmarshalJSONFrom reads a built-in's name, or a form action.
func (a *SectionFooterAction) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	if dec.PeekKind() == jsontext.KindString {
		var name SectionAction
		if err := json.UnmarshalDecode(dec, &name); err != nil {
			return err
		}
		*a = SectionFooterAction{Builtin: name}

		return nil
	}
	action := new(FormAction)
	if err := json.UnmarshalDecode(dec, action); err != nil {
		return err
	}
	*a = SectionFooterAction{Form: action}

	return nil
}

// SectionHeaderAction is an action in a section's header: a form action in a form, or in an
// infolist, a record action with its state on the record that the View page shows. It holds one of
// its fields.
type SectionHeaderAction struct {
	Form   *FormAction
	Record *EntryAction
}

// MarshalJSONTo writes the form action or the record action.
func (a SectionHeaderAction) MarshalJSONTo(enc *jsontext.Encoder) error {
	switch {
	case a.Form != nil:
		return json.MarshalEncode(enc, a.Form)
	case a.Record != nil:
		return json.MarshalEncode(enc, a.Record)
	default:
		return errEmptyUnion
	}
}

// UnmarshalJSONFrom reads a record action, which carries its `action`, or a form action.
func (a *SectionHeaderAction) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	value, err := dec.ReadValue()
	if err != nil {
		return err
	}
	var keys map[string]jsontext.Value
	if err := json.Unmarshal(value, &keys); err != nil {
		return err
	}
	if _, ok := keys["action"]; ok {
		record := new(EntryAction)
		if err := json.Unmarshal(value, record); err != nil {
			return err
		}
		*a = SectionHeaderAction{Record: record}

		return nil
	}
	form := new(FormAction)
	if err := json.Unmarshal(value, form); err != nil {
		return err
	}
	*a = SectionHeaderAction{Form: form}

	return nil
}

// EntryAction is an action that an infolist shows beside an entry's value or in a section's
// header, with what it is on the record that the page shows. The View page receives its state;
// anywhere else, it has none, and the action doesn't show.
type EntryAction struct {
	// Action is the action, as the user may see it.
	Action Action `json:"action"`
	// State is what the action is on the record. Nil where no record is, as in the resource's schema.
	State *RecordActionState `json:"state,omitzero"`
}

// Grid lays out components in as many columns as `columns` sets for the width of its container,
// and in one column below the first size that sets them. Each component spans one column unless it
// sets its `columnSpan`.
type Grid struct {
	Visibility

	// Children is the fields and layouts inside the grid.
	Children []Component `json:"children"`
	// ColumnOrder is where the grid sits in its parent's grid's order: before the others below zero,
	// after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the grid spans. It defaults to all of them.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the grid starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// Columns is the columns that the grid lays its children out in.
	Columns Responsive[int] `json:"columns"`
	// InlineLabel is whether the fields inside put their labels beside their inputs, unless a nested
	// layout says otherwise, from the `sm` container size up.
	InlineLabel *bool `json:"inlineLabel,omitzero"`
}

// Group lays out components in its own columns, without any chrome: one unless `columns` sets
// more.
type Group struct {
	Visibility

	// Children is the fields and layouts inside the group.
	Children []Component `json:"children"`
	// ColumnOrder is where the group sits in its parent's grid's order: before the others below zero,
	// after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the group spans. It defaults to all of them.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the group starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// Columns is the number of columns at each size of their container, one below the first size
	// that sets them.
	Columns *Responsive[int] `json:"columns,omitzero"`
	// Grow is false when the group keeps the fixed width of an aside in its `Flex` row, rather than
	// taking the room that the row leaves.
	Grow *bool `json:"grow,omitzero"`
	// InlineLabel is whether the fields inside put their labels beside their inputs, unless a nested
	// layout says otherwise, from the `sm` container size up.
	InlineLabel *bool `json:"inlineLabel,omitzero"`
	// Relationship is the related record that the group edits, whose fields its children are. The
	// form holds their values under the relationship's name, as an object.
	Relationship *LayoutRelationship `json:"relationship,omitzero"`
}

// Fieldset is a labelled group of components in a border, laid out in its own columns.
type Fieldset struct {
	Visibility

	// Children is the fields and layouts inside the fieldset.
	Children []Component `json:"children"`
	// ColumnOrder is where the fieldset sits in its parent's grid's order: before the others below
	// zero, after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the fieldset spans. It defaults to all of
	// them.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the fieldset starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// Columns is the columns that the fieldset lays its children out in.
	Columns Responsive[int] `json:"columns"`
	// Contained is whether the fieldset has its border, which it has unless this is false. Without
	// it, the legend still heads its components.
	Contained *bool `json:"contained,omitzero"`
	// InlineLabel is whether the fields inside put their labels beside their inputs, unless a nested
	// layout says otherwise, from the `sm` container size up.
	InlineLabel *bool `json:"inlineLabel,omitzero"`
	// Label is the legend, on the border.
	Label string `json:"label"`
	// Relationship is the related record that the fieldset edits, whose fields its children are. The
	// form holds their values under the relationship's name, as an object.
	Relationship *LayoutRelationship `json:"relationship,omitzero"`
}

// LayoutRelationship is the one related record that a layout of a form edits, of a has-one or a
// belongs-to relationship. The form takes the layout as one field, named for the relationship, which
// the layout's conditions hide, show or disable whole. Its children are named within it, so an error of one
// is at `customer.email`.
type LayoutRelationship struct {
	// DisabledWhen disables the record's fields while the condition holds over the values of the form
	// around it. The record then submits nothing.
	DisabledWhen *Expr `json:"disabledWhen,omitzero"`
	// Key is the name of the related record's key, such as `id`, under which the values of a record
	// that exists hold it. A save writes no other record than the one that the values name. It is
	// empty for a relation manager's join row, which the owner record and the related record name.
	Key string `json:"key"`
	// Label is what the panel calls the record where it names the form's fields, as in a conflict
	// of two saves.
	Label string `json:"label"`
	// Name is the relationship's name, such as `customer`.
	Name string `json:"name"`
}

// Flex lays out its components in a row once its container is `from` wide, and under one another
// below it. In the row, a component whose `grow` is false keeps the fixed width of an aside, and
// the others share the room that is left, as a main column and a sidebar do.
type Flex struct {
	Visibility

	// Children is the components of the row, in order.
	Children []Component `json:"children"`
	// ColumnOrder is where the row sits in its parent's grid's order: before the others below zero,
	// after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the row spans. It defaults to all of them.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the row starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// From is the size of its container from which the components sit in a row. Without it, they
	// always do.
	From ContainerSize `json:"from,omitzero"`
}

// FusedGroup is fields fused into one control under one label, such as a postal code and a city:
// they sit side by side in one box on one row of its `columns`, each named by its own label for
// assistive technology alone, and their errors show under the box together. Where one row can't
// hold them, they stack as separate fields.
type FusedGroup struct {
	Visibility

	// Children is the fused fields.
	Children []Component `json:"children"`
	// ColumnOrder is where the group sits in its parent's grid's order: before the others below zero,
	// after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the group spans. It defaults to all of them.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the group starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// Columns is the columns of the fields' row. A count travels in its container steps, as a grid's
	// does, and the row keeps the widest of them at every size, since a fused control never steps
	// down. Without them, each field takes a column of the row.
	Columns *Responsive[int] `json:"columns,omitzero"`
	// HelperText is the text shown under the box.
	HelperText *string `json:"helperText,omitzero"`
	// HelperTextHTML is the HTML shown under the box in place of `helperText`, which the server
	// rendered from Markdown and sanitized.
	HelperTextHTML *string `json:"helperTextHtml,omitzero"`
	// Hint is a short note under the label.
	Hint *string `json:"hint,omitzero"`
	// HintHTML is the HTML under the label in place of `hint`, which the server rendered from Markdown
	// and sanitized.
	HintHTML *string `json:"hintHtml,omitzero"`
	// Label is the label of the fused fields.
	Label string `json:"label"`
}

// Tabs show one of their [Tab]s' components at a time, with the tabs listed above them, or beside
// them when `vertical`. The page keeps the open tab's `key` in the `tab` query string, and marks
// each tab whose fields have errors.
type Tabs struct {
	Visibility

	// ActiveTab is the `key` of the tab that opens when the URL names none. It defaults to the
	// first.
	ActiveTab *string `json:"activeTab,omitzero"`
	// Children is the tabs: Tab components.
	Children []Component `json:"children"`
	// ColumnOrder is where the tabs sit in their parent's grid's order: before the others below zero,
	// after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the tabs span. It defaults to all of them.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the tabs start at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// Contained is whether the tabs and their content sit in a box of their own, which they do
	// unless this is false.
	Contained *bool `json:"contained,omitzero"`
	// InlineLabel is whether the fields inside put their labels beside their inputs, unless a nested
	// layout says otherwise, from the `sm` container size up.
	InlineLabel *bool `json:"inlineLabel,omitzero"`
	// PersistTab is whether the browser remembers the tab that the user opened, which opens on their
	// next visit when the URL names none.
	PersistTab *bool `json:"persistTab,omitzero"`
	// Vertical is whether the tabs read down a list beside their content, rather than across above
	// it. Below the `md` container size they read across, in a strip that scrolls.
	Vertical *bool `json:"vertical,omitzero"`
}

// Tab is one tab of [Tabs], whose components are laid out in its own `columns`, or else like the
// form's.
type Tab struct {
	Visibility

	// Badge is the badge after the tab's text.
	Badge *string `json:"badge,omitzero"`
	// BadgeColor is the badge's color. It defaults to gray.
	BadgeColor Color `json:"badgeColor,omitzero"`
	// BadgeCount is the field whose number of items the badge after the tab's text shows, as the user
	// changes it.
	BadgeCount *string `json:"badgeCount,omitzero"`
	// Children is the fields, entries and layouts of the tab.
	Children []Component `json:"children"`
	// Columns is the columns that the tab lays its components out in. Without them, it lays them out
	// in its form's.
	Columns *Responsive[int] `json:"columns,omitzero"`
	// Icon is the icon before the tab's text.
	Icon Icon `json:"icon,omitzero"`
	// Key is the tab's value in the `tab` query string: the slug of its label.
	Key string `json:"key"`
	// Label is the tab's text.
	Label string `json:"label"`
}

// Wizard is a form filled in one [Step] at a time. The server validates each step's fields before
// the next one opens, over the Precognition protocol on the form's own route, and the form submits
// on the last step. The page keeps the open step's `key` in the `step` query string. On the View
// page, and wherever the form is disabled, every step can be opened.
type Wizard struct {
	Visibility

	// Children is the steps: Step components.
	Children []Component `json:"children"`
	// ColumnOrder is where the wizard sits in its parent's grid's order: before the others below
	// zero, after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the wizard spans. It defaults to all of
	// them.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the wizard starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// CompletedIcon is the icon of a step that the user has completed. It defaults to a check.
	CompletedIcon Icon `json:"completedIcon,omitzero"`
	// SkippableOn is the pages on which every step can be opened from the list of steps, without
	// validating the steps before it.
	SkippableOn []Operation `json:"skippableOn,omitzero"`
	// StartStep is the `key` of the step that opens when the URL names none. It defaults to the
	// first.
	StartStep *string `json:"startStep,omitzero"`
	// SubmitLabel is the text of the button that submits the form on the last step, rather than the
	// page's own.
	SubmitLabel *string `json:"submitLabel,omitzero"`
}

// Step is one step of a [Wizard], whose components are laid out in its own `columns`, or else like
// the form's. A step that its conditions hide is skipped.
type Step struct {
	Visibility

	// Children is the fields and layouts of the step.
	Children []Component `json:"children"`
	// Columns is the columns that the step lays its components out in. Without them, it lays them out
	// in its form's.
	Columns *Responsive[int] `json:"columns,omitzero"`
	// Description is the text under the step's name.
	Description *string `json:"description,omitzero"`
	// Icon is the icon of the step.
	Icon Icon `json:"icon,omitzero"`
	// Key is the step's value in the `step` query string: the slug of its label.
	Key string `json:"key"`
	// Label is the step's name.
	Label string `json:"label"`
}

// Callout is a notice among a form's components, such as a warning about what saving does, which
// writes nothing. Its `status` gives it a color and an icon, which `color` and `icon` replace.
type Callout struct {
	Visibility

	// Color is the notice's color, rather than its status's, or gray without one.
	Color Color `json:"color,omitzero"`
	// ColumnOrder is where the callout sits in its parent's grid's order: before the others below
	// zero, after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the callout spans. It defaults to all of
	// them.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the callout starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// ControlActions is the form actions at the end of the heading's row.
	ControlActions []FormAction `json:"controlActions,omitzero"`
	// Description is the text below the heading.
	Description *string `json:"description,omitzero"`
	// FooterActions is the form actions under the description.
	FooterActions []FormAction `json:"footerActions,omitzero"`
	// Heading is the notice's heading.
	Heading string `json:"heading"`
	// Icon is the icon beside the text, rather than its status's.
	Icon Icon `json:"icon,omitzero"`
	// Status is what kind of notice it is, which gives it its color and icon, and which screen
	// readers announce before the heading.
	Status Status `json:"status,omitzero"`
}

// EmptyState is a placeholder among a form's components for something that has nothing to show
// yet, with an icon, a heading and a description. It writes nothing.
type EmptyState struct {
	Visibility

	// ColumnOrder is where the placeholder sits in its parent's grid's order: before the others below
	// zero, after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the placeholder spans. It defaults to all
	// of them.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the placeholder starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// Description is the text under the heading, such as what to do next.
	Description *string `json:"description,omitzero"`
	// Heading is what has nothing to show.
	Heading string `json:"heading"`
	// Icon is the icon above the heading.
	Icon Icon `json:"icon,omitzero"`
}

// TextPrime is a line of text among a form's components, the component "Text", in the muted text's
// color unless it sets one.
type TextPrime struct {
	Visibility

	// Color is the text's color.
	Color Color `json:"color,omitzero"`
	// ColumnOrder is where the text sits in its parent's grid's order: before the others below zero,
	// after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the text spans. It defaults to all of them.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the text starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// Content is the text.
	Content string `json:"content"`
}

// IconPrime is an icon among a form's components, the component "Icon", in the muted text's color
// unless it sets one. It is decorative unless its `label` says what it means.
type IconPrime struct {
	Visibility

	// Color is the icon's color.
	Color Color `json:"color,omitzero"`
	// ColumnOrder is where the icon sits in its parent's grid's order: before the others below zero,
	// after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the icon spans. It defaults to all of them.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the icon starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// Icon is the icon.
	Icon Icon `json:"icon"`
	// Label is what the icon means, for assistive technology and in a tooltip.
	Label *string `json:"label,omitzero"`
}

// ImagePrime is an image among a form's components, the component "Image", which fills its column
// unless it sets its size. Without `alt`, it only decorates, and assistive technology passes over
// it.
type ImagePrime struct {
	Visibility

	// Alt is the image's text alternative.
	Alt *string `json:"alt,omitzero"`
	// ColumnOrder is where the image sits in its parent's grid's order: before the others below zero,
	// after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the image spans. It defaults to all of
	// them.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the image starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// ImageHeight is the image's height in CSS pixels. Without it, the image keeps its proportions.
	ImageHeight *int `json:"imageHeight,omitzero"`
	// ImageWidth is the image's width in CSS pixels.
	ImageWidth *int `json:"imageWidth,omitzero"`
	// URL is the image's address.
	URL string `json:"url"`
}

// UnorderedList is a bulleted list of lines among a form's components.
type UnorderedList struct {
	Visibility

	// ColumnOrder is where the list sits in its parent's grid's order: before the others below zero,
	// after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the list spans. It defaults to all of them.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the list starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// Items is the lines, in order.
	Items []string `json:"items"`
}

// AIAccess is the place among a page's components where the user's AI access shows: their personal
// access tokens, with New token and Revoke, and the AI clients that they connected. The page sends
// the state as its `aiAccess` prop, which the component draws. It writes nothing.
type AIAccess struct {
	Visibility

	// ColumnOrder is where the section sits in its parent's grid's order: before the others below
	// zero, after them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its parent's grid columns the section spans. It defaults to all of
	// them.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its parent's grid that the section starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
}
