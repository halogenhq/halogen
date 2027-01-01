package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"net/http"
	"reflect"
	"slices"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/dialogoptions"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// ExportSchema is a resource's export, such as an *export.Exporter, which
// the resource resolves over its model when the panel registers.
type ExportSchema interface {
	exportBinder
}

// ImportSchema is a resource's import, such as an *imports.Importer, which
// the resource resolves over its model when the panel registers.
type ImportSchema interface {
	importBinder
}

// Their own names keep the binders' types out of the documentation.
type (
	exportBinder = bind.ExportBinder
	importBinder = bind.ImportBinder
)

// Export sets the export of the resource's list, which build returns over
// p, a probe of the model. The policy's Export decides who may run it,
// after ViewAny:
//
//	resource.Export(func(p *models.Post) *export.Exporter {
//		return export.New(export.NewColumn(&p.CanonicalURL).Label("Original URL"))
//	})
func (r *Resource[M, U]) Export[E ExportSchema](build func(p *M) E) *Resource[M, U] {
	r.engine.exporter = resolvedOver(func(probe *bind.Probe, p *M) (bind.Exporter, error) { return build(p).BindExport(probe) })

	return r
}

// Import sets the import of the resource's records, which build returns
// over p, a probe of the model. The policy's Import decides who may run it,
// or else its Create, or its ViewAny for an import that only updates:
//
//	resource.Import(func(p *models.Subscriber) *imports.Importer {
//		return imports.New(imports.NewColumn(&p.Email).RequiredMapping())
//	})
func (r *Resource[M, U]) Import[I ImportSchema](build func(p *M) I) *Resource[M, U] {
	r.engine.importer = resolvedOver(func(probe *bind.Probe, p *M) (bind.Importer, error) { return build(p).BindImport(probe) })

	return r
}

// ImportWithExtra sets the import of the resource's records as Import does,
// and hands build the probe of the extra input that FormWithExtra gave the
// form too, whose fields FillOnCreate and FillOnCreateFunc fill for the
// write's hooks:
//
//	resource.ImportWithExtra(func(s *models.Subscriber, in *SubscriberInput) *imports.Importer {
//		return imports.New(imports.NewColumn(&s.Email).RequiredMapping()).
//			FillOnCreateFunc(&in.SendConfirmation, func(options SignUpOptions) bool { return options.Confirm }).
//			Options(signUpOptions)
//	})
func (r *Resource[M, U]) ImportWithExtra[E any, I ImportSchema](build func(p *M, in *E) I) *Resource[M, U] {
	r.engine.importer = resolvedOver(func(probe *bind.Probe, p *M) (bind.Importer, error) {
		extra := reflect.TypeFor[E]()
		if r.engine.newExtra == nil || reflect.TypeOf(r.engine.newExtra()).Elem() != extra {
			return bind.Importer{}, fmt.Errorf("it takes the extra input %s, which isn't the form's: give the form the same one with FormWithExtra", extra)
		}
		beside, in := bind.NewProbe[E]()
		probe.WithExtra(beside)
		return build(p, in).BindImport(probe)
	})

	return r
}

// The export as the user's options change it, which encoded holds as Prepare returned them.
func exportWith(export *bind.Exporter, encoded jsontext.Value) (*bind.Exporter, error) {
	if export.Options == nil {
		return export, nil
	}
	options, err := export.Options.Decode(encoded)
	if err != nil {
		return nil, err
	}

	return export.With(options), nil
}

func importWith(importer *bind.Importer, encoded jsontext.Value) (*bind.Importer, error) {
	if importer.Options == nil {
		return importer, nil
	}
	options, err := importer.Options.Decode(encoded)
	if err != nil {
		return nil, err
	}

	return importer.With(options), nil
}

// chosenOptions returns the options that sent, a member of the dialog's body, holds, once they are valid, for the
// transfer's later requests and jobs.
func chosenOptions(ctx context.Context, options *bind.DialogOptions, sent jsontext.Value) (jsontext.Value, error) {
	if options == nil {
		return nil, nil
	}
	values, err := validate.Members(sent)
	if err != nil {
		return nil, err
	}
	chosen := options.NewInput()
	checked, err := validate.Check(ctx, validate.Form{Inputs: options.Inputs, Operation: schema.OperationCreate, Values: values})
	if err == nil {
		err = checked.Into(chosen)
	}
	if err != nil {
		return nil, dialogoptions.UnderMember(err)
	}

	return json.Marshal(chosen)
}

// optionsAsked answers a request that asks about the fields of the options of a dialog, or returns nil for one that starts
// the transfer.
func (p *panel) optionsAsked(r *web.Request, options *bind.DialogOptions) *web.Response {
	question := modalQuestionOf(r)
	switch {
	case question == "":
		return nil
	case options == nil:
		return web.Abort(http.StatusNotFound)
	case question == modalStateQuestion:
		return answerState(r, options.Inputs, schema.OperationCreate)
	}

	return p.formOptions(r, options.Inputs)
}

func optionRoutes(route *routing.Router, transfer string, store web.Handler) {
	part := reading(route)
	part.Post("/"+transfer+"/"+formStateSegment, modalState(store)).Name("form-state")
	part.Get("/"+transfer+"/fields/{field}/options", modalOptions(store)).Name("fields.options")
}

func (r *resource) bootTransfers(probe *bind.Probe, form bind.Form) []error {
	var problems []error
	if r.exporter != nil {
		exporter, err := r.exporter(probe)
		if err != nil {
			problems = append(problems, callsite.Within("its export", err))
		}
		r.resolved.export = &exporter
	}
	if r.importer == nil {
		return problems
	}
	importer, err := r.importer(probe)
	if err != nil {
		problems = append(problems, callsite.Within("its import", err))
	}
	for i, column := range importer.Columns {
		at := slices.IndexFunc(form.Inputs, func(input bind.Input) bool { return input.Field.Column == column.Name })
		if at < 0 {
			problems = append(problems, fmt.Errorf("its import writes %s through the form, which has no field for it: add one", column.Name))
			continue
		}
		if related := form.Inputs[at].RelatedValue; related != nil && !related.Imports() {
			problems = append(problems, fmt.Errorf("its import writes %s, a related value that a plugin keeps in rows of its own and reads from no file's text: leave the column out of the import", column.Name))
			continue
		}
		if column.Related != nil && column.Related.Several && form.Inputs[at].Link == nil {
			problems = append(problems, fmt.Errorf("its import links the records of %s, which the form's field doesn't choose: make it a form.NewBelongsToManySelect", column.Name))
			continue
		}
		if column.Label.English() == "" {
			importer.Columns[i].Label = i18n.LabelOf(form.Inputs[at].Label)
			if label := form.Inputs[at].LabelKey; label != nil {
				importer.Columns[i].Label = *label
			}
		}
		if column.Related == nil {
			importer.Columns[i].Type = form.Inputs[at].WireType()
		}
		importer.Columns[i].Translatable = form.Inputs[at].Translatable
	}
	for _, column := range slices.Sorted(maps.Keys(importer.Fill)) {
		problems = append(problems, fillProblem(form, column))
	}
	for _, column := range slices.Sorted(maps.Keys(importer.FillOptions)) {
		problems = append(problems, fillProblem(form, column))
	}
	r.resolved.imports = &importer

	return problems
}

func fillProblem(form bind.Form, column string) error {
	if slices.ContainsFunc(form.Inputs, func(input bind.Input) bool { return input.Field.Column == column }) {
		return nil
	}

	return fmt.Errorf("its import fills %s through the form, which has no field for it: add one", column)
}

// Export and Import are checked by the policy, so one of a resource without either is refused at boot.
func (r *resource) bindTransfer(action *bind.Action) string {
	switch action.Builtin {
	case bind.BuiltinExport:
		if r.exporter == nil {
			return "but the resource has no export: give it one with Export"
		}
		action.Authorize = func(ctx context.Context, _ any) error { return r.authorizeExport(ctx) }
	case bind.BuiltinImport:
		if r.importer == nil {
			return "but the resource has no import: give it one with Import"
		}
		action.Authorize = func(ctx context.Context, _ any) error { return r.authorizeImport(ctx) }
	}

	return ""
}

func (r *resource) defaultTransfers(place actionPlace) []bind.ActionItem {
	if place != placeIndexHeader {
		return nil
	}
	var items []bind.ActionItem
	toolbar := bind.Actions(r.resolved.actions.bound[placeToolbar])
	for _, builtin := range []bind.Builtin{bind.BuiltinImport, bind.BuiltinExport} {
		if builtin == bind.BuiltinImport && r.importer == nil || builtin == bind.BuiltinExport && r.exporter == nil ||
			slices.ContainsFunc(toolbar, func(action *bind.Action) bool { return action.Builtin == builtin }) {
			continue
		}
		action := bind.NewBuiltinAction(builtin, bind.ActionPage)
		r.bindTransfer(action)
		items = append(items, bind.ActionItem{Action: action})
	}

	return items
}

// A resource that exports asks the grants about its export whether its policy sets Export or not.
func (r *resource) authorizeExport(ctx context.Context) error {
	ctx, span := newTrace(r, "export").span(ctx, "authorize")
	defer span.End()
	if err := r.authorizeViewAny(ctx); err != nil {
		return err
	}

	return r.asks(ctx, "export", func(ctx context.Context, user auth.Authenticatable, _ any) error {
		if r.policy.export == nil {
			return nil
		}
		return r.policy.export(ctx, user, nil)
	}, nil)
}

// A resource that imports asks the grants about its import, then its policy's Import, or the ability that stands in.
func (r *resource) authorizeImport(ctx context.Context) error {
	return r.asks(ctx, "import", func(ctx context.Context, user auth.Authenticatable, _ any) error {
		switch {
		case r.policy.imports != nil:
			return r.policy.imports(ctx, user, nil)
		case r.resolved.imports != nil && r.resolved.imports.UpdateOnly:
			return r.authorizeViewAny(ctx)
		}
		return r.authorizeCreate(ctx)
	}, nil)
}

func (r *resource) authorizeTransfer(ctx context.Context, builtin bind.Builtin) error {
	if builtin == bind.BuiltinImport {
		return r.authorizeImport(ctx)
	}

	return r.authorizeExport(ctx)
}

func (p *panel) transferRoutes(route *routing.Router, pages *resourcePages) {
	p.recordPageRoutes(route, pages, pages.transferHandler(false, bind.BuiltinExport)((*resource).downloadExport))
	route.Name(importsRoute + ".").Group(func(route *routing.Router) {
		handle := pages.transferHandler(false, bind.BuiltinImport)
		route.Get("/imports/example", handle((*resource).importExample)).Name("example")
		p.importRoute(route.Post("/imports", handle((*resource).storeImport)).Name("store"), pages.resource)
		route.Get("/imports/{import}/failures", handle((*resource).importFailures)).Name("failures")
		route.Post("/imports/retry/{import}", handle((*resource).retryImport)).Name("retry")
		optionRoutes(route, importsRoute, handle((*resource).storeImport))
	})
}

const (
	exportsRoute = "exports"
	importsRoute = "imports"
)

func (p *panel) importRoute(route *routing.Route, resource *resource) {
	if limit := resource.importBytes(); limit > 0 {
		route.Limits(web.Limits{Uploads: limit + 1<<20})
	}
}

func (r *resource) notifiedTransfers() []string {
	var transfers []string
	if r.resolved.export != nil && r.resolved.export.CanQueue() {
		transfers = append(transfers, "its export is queued, or writes a file that doesn't stream, whose link a database notification sends")
	}
	if r.resolved.imports != nil {
		transfers = append(transfers, "its import tells its user how it went in a database notification")
	}
	for _, name := range r.queuedActions() {
		transfers = append(transfers, "its "+name+" action runs on the queue and tells its user how it went in a database notification")
	}

	return transfers
}

func (r *resource) hasTransfers() bool {
	return r.exporter != nil || r.importer != nil ||
		slices.ContainsFunc(r.managers, func(entry registeredManager) bool { return entry.manager.hasTransfers() })
}

func (r *resource) importBytes() int64 {
	if r.resolved.imports == nil {
		return 0
	}

	return r.resolved.imports.MaxBytes
}

func (p *panel) registerTransfers(app *laravel.Registrar) {
	p.jobs.register(app)
	if slices.ContainsFunc(p.resources, func(resource *resource) bool { return resource.hasTransfers() }) {
		p.jobs.registerTransfers(app)
	}
}

// The jobs of the queued work find their panel by its ID.
func registeredPanel(ctx context.Context, id string) (*panel, error) {
	found, _ := registry.From(ctx).Find(id)
	p, ok := found.(*panel)
	if !ok {
		return nil, fmt.Errorf("halogen: the application has no %s panel", id)
	}

	return p, nil
}

func panelFor(ctx context.Context, id string, user reflect.Type) (*panel, error) {
	p, err := registeredPanel(ctx, id)
	if err != nil {
		return nil, err
	}
	if p.users.Type() != user {
		return nil, fmt.Errorf("halogen: the %s panel's users aren't %s", id, user)
	}

	return p, nil
}

func (p *panel) transferRoute(at origin, verb string) string {
	if at.Relation != "" {
		verb = "relations." + verb
	}

	return p.routeName(at.Resource, verb)
}

func (p *panel) managerTransfers(at origin) (*resource, bool) {
	pages := &resourcePages{panel: p, resource: p.transferResource(at)}
	if pages.resource == nil {
		return nil, false
	}
	found := slices.IndexFunc(pages.registeredManagers(), func(entry registeredManager) bool { return entry.manager.name() == at.Relation })
	if found < 0 {
		return nil, false
	}
	manager := pages.registeredManagers()[found].manager
	related, ok := p.resourceOf(manager.relatedModel())
	if !ok {
		return nil, false
	}
	resource := manager.unbound(related)

	return resource, resource != nil
}

func (pg *resourcePages) managedTransfers(r *web.Request, relation string, transfer bind.Builtin) (*resource, error) {
	mp, err := pg.bindOffering(r, relation, offersTransfer(transfer))
	if err != nil {
		return nil, err
	}
	at := resourceOrigin(r, pg.panel, pg.resource)
	at.Record, at.Relation = r.PathValue("record"), relation
	mp.resource.placeTransfers(at)

	return mp.resource, nil
}

func (r *resource) placeTransfers(at origin) {
	r.relation.at = at
}

func (p *panel) relationTransferRoutes(route *routing.Router, pages *resourcePages) {
	route.Name(exportsRoute + ".").Group(func(route *routing.Router) {
		handle := pages.transferHandler(true, bind.BuiltinExport)
		route.Post("/exports", handle((*resource).storeExport)).Name("store")
		route.Get("/exports/streams/{token}", handle((*resource).streamExport)).Name("stream")
		route.Get("/{exports}/{file}", handle((*resource).downloadExport)).Name("show").Where("exports", routing.In("exports"))
		optionRoutes(route, exportsRoute, handle((*resource).storeExport))
	})
	route.Name(importsRoute + ".").Group(func(route *routing.Router) {
		handle := pages.transferHandler(true, bind.BuiltinImport)
		route.Get("/imports/example", handle((*resource).importExample)).Name("example")
		store := route.Post("/imports", handle((*resource).storeImport)).Name("store")
		var largest int64
		for _, entry := range pages.registeredManagers() {
			if related, ok := p.resourceOf(entry.manager.relatedModel()); ok {
				if limited := entry.manager.unbound(related); limited != nil {
					largest = max(largest, limited.importBytes())
				}
			}
		}
		if largest > 0 {
			store.Limits(web.Limits{Uploads: largest + 1<<20})
		}
		route.Get("/imports/{import}/failures", handle((*resource).importFailures)).Name("failures")
		route.Post("/imports/retry/{import}", handle((*resource).retryImport)).Name("retry")
		optionRoutes(route, importsRoute, handle((*resource).storeImport))
	})
}

// web.NewRequest's context carries a bare kernel's services, which would shadow the application's.
func builtRequest(request *http.Request) *web.Request {
	return web.NewRequest(request).WithContext(request.Context())
}
