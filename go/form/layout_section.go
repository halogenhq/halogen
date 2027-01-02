package form

import (
	"context"
	"errors"
	"fmt"
	"maps"
	"slices"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// Section is a titled group of components, which the user may collapse when
// it is Collapsible. It lays its components out in its own columns, or else
// in the form's.
type Section struct {
	fieldLayout[*Section]

	heading          string
	description      string
	texts            textKeys
	icon             schema.Icon
	columns          *schema.Responsive[int]
	aside            bool
	compact          bool
	secondary        bool
	collapsible      bool
	collapsed        bool
	persistCollapsed bool
	inlineLabel      bool
	withoutGrow      bool
	lazy             bool
	headerActions    []Action
	footerActions    []Action
	components       []Component
}

// NewSection returns a section headed by heading:
//
//	form.NewSection("Publishing").Schema(form.NewToggle(&p.Published))
func NewSection[T i18n.Words](heading T) *Section {
	words, key := messages.WordsOf(heading)
	s := &Section{heading: words}
	s.texts.set("heading", key)
	s.self, s.site = s, callsite.Here()

	return s
}

// Schema adds components to the section.
func (s *Section) Schema(components ...Component) *Section {
	s.components = append(s.components, components...)

	return s
}

// Description sets the text under the heading.
func (s *Section) Description[T i18n.Words](description T) *Section {
	var key *i18n.Label
	s.description, key = messages.WordsOf(description)
	s.texts.set("description", key)

	return s
}

// Icon sets the icon before the heading.
func (s *Section) Icon(icon schema.Icon) *Section {
	s.icon = icon

	return s
}

// Columns lays the section's components out in as many of columns as its
// container fits, one on a narrow screen.
func (s *Section) Columns(columns int) *Section {
	s.columns = new(grid.Columns(columns))

	return s
}

// ResponsiveColumns lays the section's components out in columns that
// follow the container's size.
func (s *Section) ResponsiveColumns(columns schema.Responsive[int]) *Section {
	s.columns = new(grid.Counts(columns))

	return s
}

// Aside puts the heading and the description beside the components, from the
// 3xl container size up, rather than above them.
func (s *Section) Aside() *Section {
	s.aside = true

	return s
}

// Compact draws the section tighter, as for one in a narrow column.
func (s *Section) Compact() *Section {
	s.compact = true

	return s
}

// Secondary draws the section with less weight than the others, on the
// inset surface.
func (s *Section) Secondary() *Section {
	s.secondary = true

	return s
}

// Collapsible lets the user collapse the section.
func (s *Section) Collapsible() *Section {
	s.collapsible = true

	return s
}

// Collapsed starts the section collapsed, which makes it collapsible.
func (s *Section) Collapsed() *Section {
	s.collapsible, s.collapsed = true, true

	return s
}

// PersistCollapsed has the browser remember that the user collapsed or
// expanded the section, for their next visit, which makes it collapsible.
func (s *Section) PersistCollapsed() *Section {
	s.collapsible, s.persistCollapsed = true, true

	return s
}

// InlineLabel puts the labels of the fields inside beside their inputs,
// unless a nested layout says otherwise, from the sm container size up.
func (s *Section) InlineLabel() *Section {
	s.inlineLabel = true

	return s
}

// WithoutGrow keeps the fixed width of an aside in a [Flex] row, rather than
// taking the room that the row leaves.
func (s *Section) WithoutGrow() *Section {
	s.withoutGrow = true

	return s
}

// Lazy loads the entries of an infolist's section once it shows, rather
// than with the record: the View page sends their states as the optional
// prop lazyEntries.<key>, whose key is the heading in kebab case. A lazy
// section inside it loads its own entries.
func (s *Section) Lazy() *Section {
	s.lazy = true

	return s
}

// HeaderActions adds actions to the section's header, beside its heading:
// in a form, actions that run on the form's state; in an infolist, the
// resource's record actions that entries.HeaderAction and
// entries.HeaderURLAction give, which the View page shows as the record
// offers them to the user.
func (s *Section) HeaderActions(actions ...Action) *Section {
	s.headerActions = append(s.headerActions, actions...)

	return s
}

// FooterActions adds actions under the section's components, such as the one
// that saves the section alone, action.NewSaveSectionAction().
func (s *Section) FooterActions(actions ...Action) *Section {
	s.footerActions = append(s.footerActions, actions...)

	return s
}

func (s *Section) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	what := fmt.Sprintf("the %q section", s.heading)
	shown, err := s.visibility(probe, outer, what)
	var lazy *string
	if s.lazy {
		if !outer.infolist {
			err = errors.Join(err, fmt.Errorf("%s is lazy, which only an infolist's section is: leave Lazy off in a form", what))
		}
		shown.lazy = names.Kebab(s.heading)
		lazy = &shown.lazy
	}
	children, inputs, childErr := bindChildren(probe, shown, s.components)
	var formHeader []Action
	var recordHeader []bind.HeaderAction
	var problems []error
	for _, action := range s.headerActions {
		record, ok := action.(RecordHeaderAction)
		if !ok {
			formHeader = append(formHeader, action)
			continue
		}
		if !outer.infolist {
			problems = append(problems, fmt.Errorf("%s's header has a record action, which only an infolist's section shows: add a form action", what))
			continue
		}
		bound, err := record.BindHeaderAction(probe)
		if err != nil {
			problems = append(problems, callsite.Within(what+"'s header action", err))
			continue
		}
		recordHeader = append(recordHeader, bound)
	}
	formActions, words, headerErr := bindActions(probe, "", formHeader)
	if headerErr != nil {
		problems = append(problems, callsite.Within(what+"'s header actions", headerErr))
	}
	var headerActions []schema.SectionHeaderAction
	for _, action := range formActions {
		headerActions = append(headerActions, schema.SectionHeaderAction{Form: &action})
	}
	footerActions, footerWords, footerErr := s.bindFooter(probe)
	if footerErr != nil {
		problems = append(problems, callsite.Within(what+"'s footer actions", footerErr))
	}

	component, _, err := builtin(schema.BuiltinComponent{Section: &schema.Section{
		Visibility:       shown.schema(),
		Aside:            optional.Of(s.aside),
		Children:         children,
		Collapsed:        optional.Of(s.collapsed),
		Collapsible:      optional.Of(s.collapsible),
		ColumnOrder:      s.columnOrder,
		ColumnSpan:       s.columnSpan,
		ColumnStart:      s.columnStart,
		Columns:          s.columns,
		Compact:          optional.Of(s.compact),
		Description:      optional.Of(s.description),
		Grow:             grows(s.withoutGrow),
		Heading:          s.heading,
		Icon:             s.icon,
		InlineLabel:      optional.Of(s.inlineLabel),
		Lazy:             lazy,
		PersistCollapsed: optional.Of(s.persistCollapsed),
		Secondary:        optional.Of(s.secondary),
		HeaderActions:    headerActions,
		FooterActions:    footerActions,
	}}, inputs, append(problems, err, childErr)...)
	if len(recordHeader) > 0 && outer.adjusting != nil {
		outer.adjusting.mark(&component, bind.Adjustment{Header: recordHeader})
	}
	markTexts(&component, outer, s.texts)
	if len(footerWords) > 0 && words == nil {
		words = actionWords{}
	}
	maps.Copy(words, footerWords)
	props := map[string]func(ctx context.Context) (any, error){}
	if len(headerActions) > 0 {
		props["headerActions"] = func(ctx context.Context) (any, error) {
			worded := slices.Clone(headerActions)
			for i, action := range worded {
				if action.Form == nil {
					continue
				}
				shown, err := words.word(ctx, *action.Form)
				if err != nil {
					return nil, err
				}
				worded[i].Form = &shown
			}
			return worded, nil
		}
	}
	if len(footerActions) > 0 {
		props["footerActions"] = func(ctx context.Context) (any, error) {
			worded := slices.Clone(footerActions)
			for i, action := range worded {
				if action.Form == nil {
					continue
				}
				shown, err := words.word(ctx, *action.Form)
				if err != nil {
					return nil, err
				}
				worded[i].Form = &shown
			}
			return worded, nil
		}
	}
	words.mark(&component, outer, props)

	return component, inputs, err
}

// RecordHeaderAction is a record action that an infolist's section shows in
// its header, such as entries.HeaderAction gives: the View page shows it as
// the record offers it to the user, and runs it as its header runs its
// own.
type RecordHeaderAction interface {
	Action
	headerActionBinder
}

// Its own name keeps the binder's type out of the documentation.
type headerActionBinder = bind.HeaderActionBinder

func (s *Section) bindFooter(probe *bind.Probe) ([]schema.SectionFooterAction, actionWords, error) {
	var footer []schema.SectionFooterAction
	var words actionWords
	var problems []error
	for _, action := range s.footerActions {
		bound, err := action.BindFormAction(probe, runState)
		if err != nil {
			problems = append(problems, err)
			continue
		}
		if bound.Section != "" {
			footer = append(footer, schema.SectionFooterAction{Builtin: bound.Section})
			continue
		}
		probe.AddFormAction(bound)
		footer = append(footer, schema.SectionFooterAction{Form: &bound.Schema})
		words = words.add(bound)
	}

	return footer, words, errors.Join(problems...)
}

// Fieldset is a labelled group of components in a border, laid out in its
// own columns: two, unless it sets others.
type Fieldset struct {
	fieldLayout[*Fieldset]

	label         string
	texts         textKeys
	columns       schema.Responsive[int]
	withoutBorder bool
	inlineLabel   bool
	components    []Component
	related       *relatedRecord
}

// NewFieldset returns a fieldset whose legend is label:
//
//	form.NewFieldset("Address").Schema(form.NewTextInput(&v.Street), form.NewTextInput(&v.City))
func NewFieldset[T i18n.Words](label T) *Fieldset {
	words, key := messages.WordsOf(label)
	f := &Fieldset{label: words, columns: grid.Columns(2)}
	f.texts.set("label", key)
	f.self, f.site = f, callsite.Here()

	return f
}

// Schema adds components to the fieldset.
func (f *Fieldset) Schema(components ...Component) *Fieldset {
	f.components = append(f.components, components...)

	return f
}

// Relationship makes the fieldset edit the one record of relation, a pointer to
// the field of a has_one or a belongs_to relationship of the probe that the
// resource's form function receives, in place of holding components of the
// form's own. build receives a probe of the related model, and returns its
// fields:
//
//	form.NewFieldset("Profile").Relationship(&u.Profile, func(p *models.Profile) []form.Component {
//		return []form.Component{form.NewTextInput(&p.Website).URL()}
//	})
//
// The form takes the fieldset as one field, named for the relationship, so an
// error of the record's is at customer.email. The edit page starts with the
// record that the relationship relates. A save validates its fields and writes
// them in the same transaction, through the related model's own hooks and
// events, and creates the record when there is none: a belongs_to's before the
// form's record, whose foreign key takes its key, and a has_one's after it.
// It deletes none.
//
// The policy of the related model's resource decides, and the panel refuses to
// boot without that resource. A user who may not update the record sees its
// fields read-only, and one who may not view it either, or who may not create
// the one that is missing, doesn't see the fieldset.
func (f *Fieldset) Relationship[R any](relation **R, build func(related *R) []Component) *Fieldset {
	f.related = relatedRecordOf(relation, build)

	return f
}

// Columns lays the fieldset's components out in as many of columns as its
// container fits, one on a narrow screen.
func (f *Fieldset) Columns(columns int) *Fieldset {
	f.columns = grid.Columns(columns)

	return f
}

// ResponsiveColumns lays the fieldset's components out in columns that
// follow the container's size.
func (f *Fieldset) ResponsiveColumns(columns schema.Responsive[int]) *Fieldset {
	f.columns = grid.Counts(columns)

	return f
}

// WithoutBorder leaves out the border, while the legend still heads the
// components.
func (f *Fieldset) WithoutBorder() *Fieldset {
	f.withoutBorder = true

	return f
}

// InlineLabel puts the labels of the fields inside beside their inputs,
// unless a nested layout says otherwise, from the sm container size up.
func (f *Fieldset) InlineLabel() *Fieldset {
	f.inlineLabel = true

	return f
}

func (f *Fieldset) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	what := fmt.Sprintf("the %q fieldset", f.label)
	shown, err := f.visibility(probe, outer, what)
	content, contentErr := f.related.bindIn(probe, shown, what, f.label, f.components)
	fieldset := &schema.Fieldset{
		Visibility:   shown.schema(),
		Children:     content.children,
		ColumnOrder:  f.columnOrder,
		ColumnSpan:   f.columnSpan,
		ColumnStart:  f.columnStart,
		Columns:      f.columns,
		InlineLabel:  optional.Of(f.inlineLabel),
		Label:        f.label,
		Relationship: content.relationship,
	}
	if f.withoutBorder {
		fieldset.Contained = new(false)
	}
	component, inputs, err := builtin(schema.BuiltinComponent{Fieldset: fieldset}, content.inputs, err, contentErr)
	content.adjust(&component, shown)
	markTexts(&component, outer, f.texts)

	return component, inputs, err
}

// False without grow, and absent otherwise, as a component in a Flex row grows by default.
func grows(withoutGrow bool) *bool {
	if !withoutGrow {
		return nil
	}

	return new(false)
}
