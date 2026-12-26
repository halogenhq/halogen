package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"reflect"
	"slices"
	"sync"

	laravel "go.laravel.com"
	"go.laravel.com/inertia"

	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/bundle"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

type tableView struct {
	viewer
	table *bind.Table
	// What a program's access keeps out, or nil.
	without *bind.KeptOut
}

// A userTable is a table as its viewer sees it, which every read of its records shares.
type userTable struct {
	// Without the columns that VisibleFor withholds from the viewer.
	list      *bind.Table
	hidden    []string
	withheld  bind.Withheld
	expansion bind.InfolistAccess
	readOnly  bool
	// The schema as the table was bound, without what the viewer doesn't see. Its words are no request's.
	settings schema.Table
}

// The abilities of a table's columns, asked once per request.
var userTables = laravel.OnceFor(func(ctx context.Context, view tableView) (*userTable, error) {
	list, hidden, err := view.table.ForClient(ctx, view.without)
	if err != nil {
		return nil, err
	}
	list = searchedWithoutTrash(ctx, list)
	seen := &userTable{list: list, hidden: hidden, withheld: list.Withheld(hidden)}
	seen.settings = seen.withheld.Table(view.table.Schema)
	if expansion := view.table.Expansion; expansion != nil {
		if seen.expansion, err = bind.ResolveInfolistAccess(ctx, expansion); err != nil {
			return nil, err
		}
	}
	if view.guest {
		seen.settings = accountflows.GuestSchema(schema.Resource{Table: seen.settings}).Table
		return seen, nil
	}
	if view.table.ReadOnlyFor != nil {
		if seen.readOnly, err = view.table.ReadOnlyFor.Allows(ctx); err != nil {
			return nil, err
		}
	}
	if seen.readOnly {
		seen.settings = readOnlyTable(seen.settings)
	}

	return seen, nil
})

// Sorted returns query without the levels of the columns that the viewer doesn't see.
func (t *userTable) sorted(query schema.TableQuery) schema.TableQuery {
	query.Sort = slices.DeleteFunc(slices.Clone(query.Sort), func(level schema.SortLevel) bool { return slices.Contains(t.hidden, level.Name) })
	if t.list.Board == nil && query.Layout == schema.ListLayoutBoard {
		query.Layout, query.Limits = "", nil
	}
	if t.list.Calendar == nil && query.Layout == schema.ListLayoutCalendar {
		query.Layout, query.Calendar, query.Date = "", "", ""
	}

	return query
}

// A declaration is a resource's schema as its boot bound it, with the functions that each request answers.
type declaration struct {
	schema                        *schema.Resource
	labels                        Labels
	recordActions, toolbarActions []bind.ActionItem
	tableAdjustments              []bind.TableAdjustment
	unshownSearch                 []string
	adjustments                   []bind.Adjustment
	inputs                        []bind.Input
	saveButtons                   []bind.SaveButton
	export                        *bind.Exporter
	imports                       *bind.Importer
	// What shows in the request's content locale, or names its content locales: the table's translatable columns,
	// which an export writes for each locale too, the infolist's translatable entries, the filters whose options are
	// the content locales, and the import's translatable columns.
	translatedColumns                    []string
	translatedInfolist, translatedImport bool
	localeFilters                        []string
}

// Whether a part of the schema names the panel's content locales.
func (d declaration) namesLocales() bool {
	return len(d.translatedColumns) > 0 || d.translatedInfolist || d.translatedImport || len(d.localeFilters) > 0
}

// The content locales of the request that locales names, if any.
func available(locales *schema.FormLocales) []schema.ContentLocale {
	if locales == nil {
		return nil
	}

	return locales.Available
}

// The parts of the schema that name the content locales name those of the request.
func (d declaration) inLocales(declared schema.Resource, locales *schema.FormLocales) (schema.Resource, error) {
	if locales == nil {
		return declared, nil
	}
	if len(d.translatedColumns) > 0 {
		declared.Table.Locales = locales
	}
	if d.translatedInfolist && declared.Infolist != nil {
		infolist := *declared.Infolist
		infolist.Locales = locales
		declared.Infolist = &infolist
	}
	if len(d.localeFilters) == 0 {
		return declared, nil
	}
	options := make(schema.FilterOptions, len(locales.Available))
	for i, locale := range locales.Available {
		options[i] = schema.SelectOption{Value: locale.Code, Label: locale.Label}
	}
	encoded, err := json.Marshal(options)
	if err != nil {
		return schema.Resource{}, err
	}
	filters := slices.Clone(declared.Table.Filters)
	for i, filter := range filters {
		if slices.Contains(d.localeFilters, filter.Name) {
			filter.Props = maps.Clone(filter.Props)
			filter.Props["options"] = encoded
			filters[i] = filter
		}
	}
	declared.Table.Filters = filters

	return declared, nil
}

// Revision is the hash of everything that the boot decides of the schema. A
// request's answer goes over it, so it is built of an answer that changes
// nothing and leaves nothing out.
func (d declaration) revision() (string, error) {
	neutral := schemaAnswer{
		Slug: d.schema.Slug, ModelLabel: d.labels.ModelLabel, PluralModelLabel: d.labels.PluralModelLabel, NavigationLabel: d.labels.NavigationLabel,
		RecordActions: neutralActions(d.recordActions), ToolbarActions: neutralActions(d.toolbarActions),
	}
	if d.export != nil {
		neutral.ExportLabels, neutral.ExportOptions = make([]string, len(d.export.Columns)), new(actionAnswer)
	}
	if d.imports != nil {
		neutral.ImportLabels, neutral.ImportOptions = make([]string, len(d.imports.Columns)), new(actionAnswer)
	}
	declared, err := d.build(&neutral)
	if err != nil {
		return "", err
	}
	// Another version of Halogen may draw another schema from the same declaration.
	encoded, err := canonical(struct {
		Version string
		Schema  schema.Resource
	}{ownVersion(), declared})

	return bundle.ContentHash(encoded), err
}

var ownVersion = sync.OnceValue(func() string { return optional.Value(moduleVersion(builtModules(), declaration{})) })

func neutralActions(items []bind.ActionItem) []actionAnswer {
	answers := make([]actionAnswer, len(items))
	for i, item := range items {
		switch {
		case item.Action != nil:
			answers[i] = neutralAction(item.Action)
		case item.Group != nil:
			answers[i].Items = neutralActions(item.Group.Items)
		}
	}

	return answers
}

func neutralAction(action *bind.Action) actionAnswer {
	var answer actionAnswer
	for _, footer := range action.Footers {
		answer.Footers = append(answer.Footers, neutralAction(footer))
	}

	return answer
}

// A schemaAnswer is all that a request decides of a resource's schema: what its user may see of it, in the request's
// words. The schema is built from the declaration and the answer alone, with neither the request nor the user, so the
// browser keeps it under a hash of the two: two schemas that differ never share a key. What can't be named, such as a
// plugin's columns, is here as it is shown.
type schemaAnswer struct {
	Slug             string              `json:"slug"`
	Breadcrumbs      []schema.Breadcrumb `json:"breadcrumbs,omitempty"`
	Locale           string              `json:"locale"`
	ModelLabel       string              `json:"modelLabel"`
	PluralModelLabel string              `json:"pluralModelLabel"`
	NavigationLabel  string              `json:"navigationLabel"`
	Guest            bool                `json:"guest,omitzero"`
	ReadOnly         bool                `json:"readOnly,omitzero"`
	// Whether the policy's Reorder denies the order to the user.
	Unordered      bool                `json:"unordered,omitzero"`
	Withheld       bind.Withheld       `json:"withheld"`
	Table          bind.AdjustedTable  `json:"table,omitempty"`
	Expansion      bind.InfolistAccess `json:"expansion,omitzero"`
	Infolist       bind.InfolistAccess `json:"infolist,omitzero"`
	RecordActions  []actionAnswer      `json:"recordActions,omitempty"`
	ToolbarActions []actionAnswer      `json:"toolbarActions,omitempty"`
	Added          shownAdditions      `json:"added"`
	OpenToAI       bool                `json:"openToAi,omitzero"`
	// UnshownSearch labels what the search looks in that no column shows.
	UnshownSearch []string `json:"unshownSearch,omitempty"`
	// Whether the user may export and import.
	Exports       bool          `json:"exports,omitzero"`
	Imports       bool          `json:"imports,omitzero"`
	ExportLabels  []string      `json:"exportLabels,omitempty"`
	ImportLabels  []string      `json:"importLabels,omitempty"`
	ExportOptions *actionAnswer `json:"exportOptions,omitempty"`
	ImportOptions *actionAnswer `json:"importOptions,omitempty"`
	Form          formAnswer    `json:"form"`
	// The panel's content locales as the request labels them, for a table, an infolist or a filter that names them.
	Locales *schema.FormLocales `json:"locales,omitzero"`

	declaration declaration
	revision    string
	built       func() (schema.Resource, error)
}

// What a plugin adds to the resources of its panel, as the request shows it.
type shownAdditions struct {
	RecordActions  []schema.ActionItem `json:"recordActions,omitempty"`
	ToolbarActions []schema.ActionItem `json:"toolbarActions,omitempty"`
	Columns        []schema.Column     `json:"columns,omitempty"`
	Filters        []schema.Filter     `json:"filters,omitempty"`
}

type accessView struct {
	viewer
	resource *resource
}

// What the fields' VisibleFor and EditableFor leave the viewer, asked once per request.
var formAccesses = laravel.OnceFor(func(ctx context.Context, view accessView) (bind.Access, error) {
	return bind.ResolveAccess(ctx, view.resource.formInputs())
})

// What the form, the View page or a row's expansion hides from the viewer, asked once per request. Each of them hides a
// name that it declares and shows none of.
var hidingAccesses = laravel.OnceFor(func(ctx context.Context, view accessView) (bind.Access, error) {
	fields, err := view.resource.fieldAccess(ctx)
	if err != nil {
		return bind.Access{}, err
	}
	// The form shows a name that an entry has beside a field as the field's own ability has it.
	form := slices.DeleteFunc(slices.Clone(view.resource.resolved.entries.form), func(entry bind.Entry) bool {
		return slices.ContainsFunc(view.resource.formInputs(), func(input bind.Input) bool { return input.Field.Column == entry.Name })
	})
	parts := [][]bind.Entry{form}
	for _, infolist := range view.resource.infolists() {
		if infolist != nil {
			parts = append(parts, infolist.Entries)
		}
	}
	for _, entries := range parts {
		hidden, err := bind.ResolveEntryAccess(ctx, entries)
		if err != nil {
			return bind.Access{}, err
		}
		fields = fields.Hiding(hidden)
	}

	return fields, nil
})

type schemaView struct {
	viewer
	resource *resource
	// What a program's access keeps out, or nil.
	without *bind.KeptOut
}

var schemaAnswers = laravel.OnceFor(func(ctx context.Context, view schemaView) (*schemaAnswer, error) {
	table, err := view.resource.tableFor(ctx)
	if err != nil {
		return nil, err
	}
	d := view.resource.declaration()
	labels := d.labels.In(ctx)
	answer := &schemaAnswer{
		Slug: d.schema.Slug, Breadcrumbs: d.schema.Breadcrumbs, Locale: view.locale,
		ModelLabel: labels.ModelLabel, PluralModelLabel: labels.PluralModelLabel, NavigationLabel: labels.NavigationLabel,
		Guest: view.guest, ReadOnly: table.readOnly, Withheld: table.withheld, Expansion: table.expansion,
		declaration: d, revision: view.resource.schemaRevision(),
	}
	if infolist := view.resource.resolved.entries.infolist; infolist != nil {
		if answer.Infolist, err = bind.ResolveInfolistAccess(ctx, infolist); err != nil {
			return nil, err
		}
	}
	if locales, ok := bind.ContentLocalesOf(ctx); ok && d.namesLocales() {
		answer.Locales = &locales
	}
	panel, _ := ctx.Value(panelKey{}).(*panel)
	answer.OpenToAI = view.resource.exposure(panel, bind.InterfaceAI).Reads
	answer.UnshownSearch = bind.SearchNames(ctx, d.unshownSearch)
	answer.built = sync.OnceValues(func() (schema.Resource, error) { return d.build(answer) })
	if answer.Table, err = bind.ResolveTable(ctx, d.tableAdjustments); err != nil {
		return nil, err
	}
	if answer.Added, err = view.resource.additions(ctx); err != nil {
		return nil, err
	}
	if view.guest {
		answer.Added.RecordActions, answer.Added.ToolbarActions = nil, nil
		return answer, nil
	}
	if answer.RecordActions, err = answerActions(ctx, d.recordActions); err != nil {
		return nil, err
	}
	if answer.ToolbarActions, err = answerActions(ctx, d.toolbarActions); err != nil {
		return nil, err
	}
	if answer.Unordered, err = view.resource.isUnordered(ctx); err != nil {
		return nil, err
	}
	if answer.Exports, err = view.offersTransfer(ctx, bind.BuiltinExport, d.export != nil); err != nil {
		return nil, err
	}
	if answer.Imports, err = view.offersTransfer(ctx, bind.BuiltinImport, d.imports != nil); err != nil {
		return nil, err
	}
	if err := answer.transfers(ctx, d); err != nil {
		return nil, err
	}
	answer.Form, err = answerForm(ctx, view.resource)

	return answer, err
})

func (a *schemaAnswer) transfers(ctx context.Context, d declaration) (err error) {
	if a.Exports {
		a.ExportLabels = d.export.Labels(ctx)
		if a.ExportOptions, err = answerOptions(ctx, d.export.Options); err != nil {
			return err
		}
	}
	if a.Imports {
		a.ImportLabels = d.imports.InLocales(available(a.Locales)).Labels(ctx)
		a.ImportOptions, err = answerOptions(ctx, d.imports.Options)
	}

	return err
}

func (view schemaView) offersTransfer(ctx context.Context, builtin bind.Builtin, declared bool) (bool, error) {
	// Without a user, the schema is the one that the resource declares.
	if !declared || view.user == nil {
		return declared, nil
	}

	if !view.resource.placesTransfer(builtin) {
		return false, nil
	}

	return isAllowed(view.resource.authorizeTransfer(ctx, builtin))
}

// Whether a page or the toolbar holds the action that opens the dialog. A relation manager's header holds its own.
func (r *resource) placesTransfer(builtin bind.Builtin) bool {
	if r.relation != nil {
		return true
	}
	for place := range places {
		if slices.ContainsFunc(bind.Actions(r.resolved.actions.bound[place]), func(action *bind.Action) bool { return action.Builtin == builtin }) {
			return true
		}
	}

	return false
}

func answerOptions(ctx context.Context, options *bind.DialogOptions) (*actionAnswer, error) {
	if options == nil {
		return nil, nil
	}
	answer, err := answerAction(ctx, options.Action)

	return &answer, err
}

func shownOptions(options *bind.DialogOptions, answer *actionAnswer) ([]schema.Component, error) {
	if options == nil || answer == nil {
		return nil, nil
	}
	shown, err := answer.action(options.Action)

	return shown.Schema, err
}

func (d declaration) build(answer *schemaAnswer) (schema.Resource, error) {
	declared := *d.schema
	declared.Slug, declared.Breadcrumbs = answer.Slug, answer.Breadcrumbs
	declared.ModelLabel, declared.PluralModelLabel, declared.NavigationLabel = answer.ModelLabel, answer.PluralModelLabel, answer.NavigationLabel
	if answer.OpenToAI {
		declared.OpenToAI = new(true)
	}
	table := declared.Table
	var err error
	if !answer.Guest {
		if table.RecordActions, err = shownActions(d.recordActions, answer.RecordActions); err != nil {
			return schema.Resource{}, err
		}
		if table.ToolbarActions, err = shownActions(d.toolbarActions, answer.ToolbarActions); err != nil {
			return schema.Resource{}, err
		}
		table.RecordActions = append(table.RecordActions, answer.Added.RecordActions...)
		table.ToolbarActions = append(table.ToolbarActions, answer.Added.ToolbarActions...)
	}
	table.Columns = slices.Concat(table.Columns, answer.Added.Columns)
	table.Filters = slices.Concat(table.Filters, answer.Added.Filters)
	if table, err = answer.Table.Table(table); err != nil {
		return schema.Resource{}, err
	}
	if declared.Table, err = shownExpansion(bind.SearchLabels(answer.Withheld.Table(table), answer.UnshownSearch), answer.Expansion); err != nil {
		return schema.Resource{}, err
	}
	if declared.Infolist, err = d.infolistFor(answer.Infolist); err != nil {
		return schema.Resource{}, err
	}
	if declared, err = d.inLocales(declared, answer.Locales); err != nil {
		return schema.Resource{}, err
	}
	if answer.Guest {
		return accountflows.GuestSchema(declared), nil
	}
	if answer.Unordered {
		declared.Table.Reorderable = nil
	}
	if answer.ReadOnly {
		declared.Table = readOnlyTable(declared.Table)
	}
	if answer.Exports {
		sheet := d.export.Sheet(declared.Table.Columns, answer.ExportLabels, answer.Withheld.Columns)
		declared.Table.Exporter = new(d.export.Schema(sheet.InLocales(d.translatedColumns, available(answer.Locales))))
		if declared.Table.Exporter.Options, err = shownOptions(d.export.Options, answer.ExportOptions); err != nil {
			return schema.Resource{}, err
		}
	}
	if answer.Imports {
		declared.Table.Importer = new(d.imports.InLocales(available(answer.Locales)).Schema(answer.ImportLabels))
		if declared.Table.Importer.Options, err = shownOptions(d.imports.Options, answer.ImportOptions); err != nil {
			return schema.Resource{}, err
		}
	}
	declared.Form, err = answer.Form.form(declared.Form)

	return declared, err
}

func (d declaration) infolistFor(access bind.InfolistAccess) (*schema.Infolist, error) {
	if d.schema.Infolist == nil {
		return nil, nil
	}
	shown, err := access.Infolist(*d.schema.Infolist)

	return &shown, err
}

func shownExpansion(table schema.Table, access bind.InfolistAccess) (schema.Table, error) {
	if table.Expansion == nil {
		return table, nil
	}
	expansion, err := access.Infolist(*table.Expansion)
	table.Expansion = &expansion

	return table, err
}

// A formAnswer is what a request decides of a resource's form.
type formAnswer struct {
	Adjusted bind.Adjusted             `json:"adjusted"`
	Access   bind.Access               `json:"access"`
	Defaults map[string]jsontext.Value `json:"defaults,omitempty"`
	// The modals of the relationship selects, on their components.
	Grants bind.Adjusted `json:"grants,omitzero"`
	// The panel's content locales as the request labels them, for a form with a translatable field.
	Locales *schema.FormLocales `json:"locales,omitzero"`
	// The save buttons that the user's abilities allow, before Access.
	SaveButtons []schema.SaveButton `json:"saveButtons,omitempty"`
}

func answerForm(ctx context.Context, resource *resource) (formAnswer, error) {
	d := resource.declaration()
	var answer formAnswer
	var err error
	if answer.Access, err = resource.fieldAccess(ctx); err != nil {
		return formAnswer{}, err
	}
	if answer.Adjusted, err = bind.ResolveAdjustments(ctx, d.adjustments); err != nil {
		return formAnswer{}, err
	}
	if answer.Defaults, err = bind.ResolveDefaults(ctx, d.inputs); err != nil {
		return formAnswer{}, err
	}
	if answer.SaveButtons, err = bind.ResolveSaveButtons(ctx, d.saveButtons); err != nil {
		return formAnswer{}, err
	}
	if locales, ok := bind.ContentLocalesOf(ctx); ok && len(bind.Translatable(d.inputs)) > 0 {
		answer.Locales = &locales
	}
	var grants []bind.Adjustment
	for _, adjustment := range d.adjustments {
		if adjustment.Select == nil {
			continue
		}
		modals, err := resource.selectModals(ctx, answer.Access, *adjustment.Select)
		if err != nil {
			return formAnswer{}, err
		}
		granted := make(map[string]bind.SelectModals, len(modals))
		for kind, of := range modals {
			granted[kind] = of.grant
		}
		grants = append(grants, bind.Adjustment{Path: adjustment.Path, Props: func(context.Context) (map[string]any, error) { return bind.ModalProps(granted), nil }})
	}
	answer.Grants, err = bind.ResolveAdjustments(ctx, grants)

	return answer, err
}

func (a formAnswer) form(declared schema.Form) (schema.Form, error) {
	// The components that an adjustment drops would move the others from their places.
	form, err := a.Grants.Form(declared)
	if err != nil {
		return schema.Form{}, err
	}
	if form, err = a.Adjusted.Form(form); err != nil {
		return schema.Form{}, err
	}
	form = bind.Fill(a.Access.Form(form), a.Defaults)
	form.Locales, form.SaveButtons = a.Locales, a.Access.SaveButtons(a.SaveButtons)

	return form, nil
}

func (a formAnswer) locked(inputs []bind.Input) formAnswer {
	a.Access, a.Grants, a.SaveButtons = a.Access.LockAll(inputs), bind.Adjusted{}, nil

	return a
}

// A formLock is what locks a record's form: every field read-only, under the reason when there is one.
type formLock struct {
	Reason string     `json:"reason,omitempty"`
	Form   formAnswer `json:"form"`
}

func (l formLock) form(declared schema.Form) (schema.Form, error) {
	form, err := l.Form.form(declared)
	if err != nil {
		return schema.Form{}, err
	}
	form.Locked = new(true)
	if l.Reason != "" {
		notice, err := schema.ComponentOf(schema.BuiltinComponent{Callout: &schema.Callout{Heading: l.Reason, Status: schema.StatusWarning}})
		if err != nil {
			return schema.Form{}, err
		}
		form.Components = append([]schema.Component{notice}, form.Components...)
	}

	return form, nil
}

// What a page changes of the resource's schema, each part under the key with the answer.
type schemaChanges struct {
	// The pages above the resource's own.
	Crumbs []schema.Breadcrumb `json:"crumbs,omitempty"`
	// What the create page's URL fills its fields with.
	Fill map[string]jsontext.Value `json:"fill,omitempty"`
	Lock *formLock                 `json:"lock,omitzero"`
	// The form that a guest reads on the View page, or one whose related records' layouts follow the page's record.
	Form     *formAnswer      `json:"form,omitzero"`
	Infolist *schema.Infolist `json:"infolist,omitzero"`
}

func (a *schemaAnswer) changed(changes schemaChanges) (schema.Resource, error) {
	declared, err := a.built()
	if err != nil {
		return schema.Resource{}, err
	}
	declared.Breadcrumbs = slices.Concat(changes.Crumbs, declared.Breadcrumbs)
	if changes.Infolist != nil {
		declared.Infolist = changes.Infolist
	}
	switch {
	case changes.Lock != nil:
		declared.Form, err = changes.Lock.form(a.declaration.schema.Form)
	case changes.Form != nil:
		declared.Form, err = changes.Form.form(a.declaration.schema.Form)
	}
	declared.Form = bind.Fill(declared.Form, changes.Fill)

	return declared, err
}

// The pages of a resource share the prop, which the browser keeps until its key changes. A partial reload that doesn't
// ask for it answers nothing, and a visit of a browser that holds it builds none of it.
func schemaProp(ctx context.Context, live *panelBroadcasting, resource *resource, change func() (schemaChanges, error)) *inertia.Prop {
	return inertia.Lazy(func(context.Context) (*inertia.Prop, error) {
		answer, err := resource.schemaAnswer(ctx)
		if err != nil {
			return nil, err
		}
		changes, err := change()
		if err != nil {
			return nil, err
		}
		listed, err := answer.declaration.infolistFor(answer.Infolist)
		if err != nil {
			return nil, err
		}
		// A record that shows what every record shows has the list's schema, which the browser keeps.
		if reflect.DeepEqual(changes.Infolist, listed) {
			changes.Infolist = nil
		}
		key, err := schemaKey(live, answer, changes)
		if err != nil {
			return nil, err
		}

		// The drawings follow from the schema, so they stay out of the key.
		return inertia.Lazy(func(context.Context) (schema.Resource, error) {
			declared, err := answer.changed(changes)
			if err != nil {
				return schema.Resource{}, err
			}
			live.liveTable(&declared.Table)
			declared.IconNodes = icons.Of(declared)

			return declared, nil
		}).Once().As(key), nil
	})
}

func schemaKey(live *panelBroadcasting, answer *schemaAnswer, changes schemaChanges) (string, error) {
	return onceKey("schema."+answer.Slug, struct {
		Revision  string        `json:"revision"`
		Answer    *schemaAnswer `json:"answer"`
		Changes   schemaChanges `json:"changes"`
		Live      bool          `json:"live"`
		Connected bool          `json:"connected"`
	}{answer.revision, answer, changes, live.enabled, live.isConnected()})
}

func (r *resource) declaration() declaration {
	return declaration{
		schema: &r.resolved.declared, labels: r.labels,
		recordActions: r.resolved.actions.bound[placeRecord], toolbarActions: r.resolved.actions.bound[placeToolbar],
		tableAdjustments: r.resolved.list.Adjustments, unshownSearch: r.resolved.list.UnshownSearch, adjustments: r.resolved.adjustments, inputs: r.resolved.inputs, saveButtons: r.resolved.saveButtons,
		export: r.resolved.export, imports: r.resolved.imports,
		translatedColumns: r.resolved.list.Translatable, localeFilters: r.resolved.list.LocaleFilters(),
		translatedInfolist: r.resolved.entries.infolist != nil && len(r.resolved.entries.infolist.Translatable()) > 0,
		translatedImport:   r.resolved.imports != nil && slices.ContainsFunc(r.resolved.imports.Columns, func(column bind.ImportColumn) bool { return column.Translatable }),
	}
}

func (r *resource) schemaRevision() string {
	return r.resolved.revision
}

func (r *resource) tableFor(ctx context.Context) (*userTable, error) {
	return userTables(ctx, tableView{viewerOf(ctx, r.users), r.listIn(ctx), r.keptOut(ctx)})
}

func (r *resource) fieldAccess(ctx context.Context) (bind.Access, error) {
	return formAccesses(ctx, accessView{viewerOf(ctx, r.users), r})
}

// hidingAccess hides from a record what any part of the panel hides from the viewer, its lists' tables among them: a program
// and the timeline read more of a record than the part that shows it.
func (r *resource) hidingAccess(ctx context.Context) (bind.Access, error) {
	access, err := hidingAccesses(ctx, accessView{viewerOf(ctx, r.users), r})
	if err != nil {
		return bind.Access{}, err
	}
	for _, list := range r.everyList() {
		seen, err := list.tableFor(ctx)
		if err != nil {
			return bind.Access{}, err
		}
		access = access.Hiding(bind.HidingNames(seen.hidden))
	}

	return access, nil
}

func (r *resource) schemaAnswer(ctx context.Context) (*schemaAnswer, error) {
	return schemaAnswers(ctx, schemaView{viewerOf(ctx, r.users), r, r.keptOut(ctx)})
}

// The request's readers share what it returns, so they replace its slices and maps rather than write to them.
func (r *resource) declaredFor(ctx context.Context) (schema.Resource, error) {
	answer, err := r.schemaAnswer(ctx)
	if err != nil {
		return schema.Resource{}, err
	}

	return answer.built()
}

func (r *resource) isUnordered(ctx context.Context) (bool, error) {
	if r.resolved.list.Reorder == nil {
		return false, nil
	}
	allowed, err := isAllowed(r.asks(ctx, "reorder", r.policy.reorder, nil))

	return !allowed, err
}
