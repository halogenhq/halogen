package halogen

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/model"
	"go.laravel.com/routing"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// The segment under a resource's path that its lenses' paths go through.
const lensesSegment = "lenses"

// Lens is another list of a resource's records at {resource}/lenses/{name},
// with a table and a query of its own, as Nova's lenses are. The resource's
// Lenses takes it, and its list's sub-navigation links to it:
//
//	panels.NewLens[models.Product]("low-stock").
//		Table(func(p *models.Product) *table.Table {
//			return table.New(table.NewTextColumn(&p.Name), table.NewTextColumn(&p.Stock)).
//				DefaultSort(&p.Stock, table.SortDirectionAsc)
//		}).
//		QueryFunc(func(ctx context.Context, query *model.Builder[models.Product], user *models.User) *model.Builder[models.Product] {
//			return query.Where("stock", "<", 10)
//		})
//
// Everything but the table and its query stays the resource's: whoever may
// list its records opens its lenses, unless VisibleFor asks for more, a lens reads the records that the
// resource's QueryFunc and the tenant let its user reach, and each record's
// actions and pages are the resource's, under its policy. A lens shows none
// of the list's widgets.
type Lens[M any, U auth.Authenticatable] struct {
	engine *lens
}

type lens struct {
	site     callsite.Site
	name     string
	label    string
	labelKey *i18n.Label
	icon     schema.Icon
	table    func(probe *bind.Probe, title string) (bind.Table, error)
	narrowed bind.Narrowed
	// Who opens it of those who list the records, everyone when nil.
	visibleFor *users.Named
}

// NewLens returns the lens at {resource}/lenses/{name} of a resource of the
// model M, whose name is in kebab case and gives its label, as in "Low
// stock".
func (Typed[U]) NewLens[M any](name string) *Lens[M, U] {
	label := bind.Field{Column: strings.ReplaceAll(name, "-", "_")}.Label()

	return &Lens[M, U]{&lens{site: callsite.Here(), name: name, label: label}}
}

// Label sets the lens's name in the sub-navigation and over its table.
func (l *Lens[M, U]) Label[T i18n.Words](label T) *Lens[M, U] {
	l.engine.label, l.engine.labelKey = messages.WordsOf(label)

	return l
}

// Icon sets the icon of the lens's item in the sub-navigation.
func (l *Lens[M, U]) Icon(icon schema.Icon) *Lens[M, U] {
	l.engine.icon = icon

	return l
}

// Table sets the lens's table, which build returns over p, a probe of the
// model, as for the resource's own. It takes everything that a resource's
// table takes but Reorderable, and the resource's form writes its editable
// columns.
func (l *Lens[M, U]) Table[T TableSchema](build func(p *M) T) *Lens[M, U] {
	l.engine.table = tableOver(build)

	return l
}

// Scope keeps the lens to the records that scope keeps of those that the
// panel's user reaches through the resource:
//
//	panels.NewLens[models.Product]("low-stock").Scope(func(query *model.Builder[models.Product]) *model.Builder[models.Product] {
//		return query.WhereLt("stock", 10)
//	})
//
// Everything that the list reads starts from them: its rows, tabs,
// summaries, selections and exports. Give the order to the table's
// DefaultSort or DefaultSortBy.
func (l *Lens[M, U]) Scope(scope func(query *model.Builder[M]) *model.Builder[M]) *Lens[M, U] {
	l.engine.narrowed.Scope = bind.ScopeOf(scope)

	return l
}

// QueryFunc narrows the lens as Scope does, for the request on ctx and its
// user. With both, the lens keeps the records that both keep.
func (l *Lens[M, U]) QueryFunc(narrow func(ctx context.Context, query *model.Builder[M], user *U) (*model.Builder[M], error)) *Lens[M, U] {
	l.engine.narrowed.Query = bind.QueryOf(narrow)

	return l
}

// VisibleFor opens the lens only to the users whom ability allows, of those
// who may list the resource's records:
//
//	panels.NewLens[models.Order]("unpaid").Table(unpaid).VisibleFor(policies.ViewFinances)
//
// It leaves any other user's sub-navigation, its address answers them with a
// 403, and a program of theirs finds no such lens. It tidies the panel: the
// policy and the query guard the records.
func (l *Lens[M, U]) VisibleFor[A ~func() auth.Ability[U]](ability A) *Lens[M, U] {
	l.engine.visibleFor = users.NamedOf(ability)

	return l
}

// Lenses sets the other lists of the resource's records, which its list's
// sub-navigation links to after the list itself, in order. In a cluster they
// follow the resource in the cluster's:
//
//	resource.Lenses(panels.NewLens[models.Product]("low-stock").Table(lowStock))
func (r *Resource[M, U]) Lenses(lenses ...*Lens[M, U]) *Resource[M, U] {
	r.engine.lenses = nil
	for _, lens := range lenses {
		r.engine.lenses = append(r.engine.lenses, lens.engine)
	}

	return r
}

func lensPath(slug, name string) string {
	return slug + "/" + lensesSegment + "/" + name
}

// The list's path under the panel's, which what the list asks for goes under. The pages of a lens's records stay under
// the resource's slug.
func (r *resource) listPath() string {
	if r.lens == nil {
		return r.labels.Slug
	}

	return lensPath(r.labels.Slug, r.lens.name)
}

// Each list of the resource's records: its own, then its lenses'.
func (r *resource) everyList() []*resource {
	own := cmp.Or(r.resolved.lensOf, r)

	return append([]*resource{own}, own.resolved.lensLists...)
}

// What shows a record's entries: the View page, and a row's expansion in each of the lists. One that the resource lacks
// is nil.
func (r *resource) infolists() []*bind.Infolist {
	shown := []*bind.Infolist{r.resolved.entries.infolist}
	for _, list := range r.everyList() {
		shown = append(shown, list.resolved.list.Expansion)
	}

	return shown
}

// The resource with its lens name in place of its list, or nil for a name that no lens of it has.
func (r *resource) lensNamed(name string) *resource {
	for _, list := range r.resolved.lensLists {
		if list.lens.name == name {
			return list
		}
	}

	return nil
}

// The resource's lists through the lenses that the user on ctx opens.
func (r *resource) lensesFor(ctx context.Context) ([]*resource, error) {
	var opened []*resource
	for _, list := range r.resolved.lensLists {
		allowed, err := list.lens.visibleFor.Allows(ctx)
		if err != nil {
			return nil, err
		}
		if allowed {
			opened = append(opened, list)
		}
	}

	return opened, nil
}

func (p *panel) listAt(path string) *resource {
	if resource := p.resourceBySlug(path); resource != nil {
		return resource
	}
	slug, name, ok := strings.Cut(path, "/"+lensesSegment+"/")
	if !ok {
		return nil
	}
	resource := p.resourceBySlug(slug)
	if resource == nil {
		return nil
	}

	return resource.lensNamed(name)
}

// declared is the resource as its boot found it, of which each lens boots a copy with its own table.
func (r *resource) bootLenses(declared resource) []error {
	if r.lens != nil || len(r.lenses) == 0 {
		return nil
	}
	if r.isNested() {
		return []error{errors.New("a nested resource has no Lenses, since its list is a page of its parent record: give its table a tab instead")}
	}
	var problems []error
	for i, lens := range r.lenses {
		refuse := func(problem error) {
			problems = append(problems, lens.site.At(callsite.Within("its "+lens.name+" lens", problem)))
		}
		named := r.lensNameProblem(i)
		if named != nil {
			refuse(named)
		}
		if strings.TrimSpace(lens.label) == "" {
			refuse(errors.New("it has an empty label: give it one with Label, or drop Label to keep its name's"))
		}
		if err := errors.Join(lens.narrowed.Problem("its"), lens.visibleFor.Problem("its VisibleFor")); err != nil {
			refuse(err)
		}
		list := declared
		list.site, list.lens, list.resolved.lensOf, list.table = lens.site, lens, r, lens.table
		list.managers, list.subNavigation, list.widgets = nil, nil, resourceWidgets{}
		list.search, list.lifecycle.reorderHooks = globalSearch{}, reorderHooks{}
		if err := list.boot(); err != nil {
			refuse(err)
			continue
		}
		if len(list.resolved.list.Schema.Columns) == 0 {
			refuse(errors.New("it has no columns: give it some in its Table"))
		}
		if list.resolved.list.Reorder != nil {
			refuse(errors.New("it can't reorder its records, which are some of those that the order holds: reorder them in the resource's own Table, and drop the lens's Reorderable"))
		}
		if list.resolved.list.Tree != nil {
			refuse(errors.New("it can't show a tree, which needs every record of the resource: show it in the resource's own Table, and drop the lens's Tree"))
		}
		list.resolved.list.WithholdAs(&r.resolved.list)
		if named == nil {
			r.resolved.lensLists = append(r.resolved.lensLists, &list)
		}
	}

	return problems
}

func (r *resource) lensNameProblem(index int) error {
	name := r.lenses[index].name
	switch {
	case !names.IsKebab(name):
		return fmt.Errorf("its name isn't in kebab case: give NewLens one that is, such as %q", names.Kebab(name))
	case names.IsRecordSegment(name):
		return errors.New("it has the name of one of a record's own routes, which would shadow it: give NewLens another")
	case slices.ContainsFunc(r.lenses[:index], func(other *lens) bool { return other.name == name }):
		return errors.New("it is declared twice: give each its own name")
	case slices.ContainsFunc(r.resolved.list.Tabs, func(tab bind.Tab) bool { return tab.Name == name }):
		return errors.New("it has the name of one of the list's tabs, and a program reads both by name: give NewLens another")
	}

	return nil
}

func (r *resource) lensOwner(owner string) string {
	return owner + "'s " + r.lens.name + " lens"
}

func (p *panel) lensProblems(resource *resource, owner string) []error {
	var problems []error
	children := p.nestedUnder(resource)
	for _, list := range resource.resolved.lensLists {
		owner := list.lensOwner(owner)
		problems = append(problems, p.liveChannelProblems(list, owner)...)
		if p.tenancy != nil {
			for _, problem := range list.ownershipFieldProblems(p.tenancy.model()) {
				problems = append(problems, callsite.Within("halogen: "+owner, problem))
			}
		}
		for _, child := range children {
			if child.Labels().Slug == list.lens.name {
				problems = append(problems, fmt.Errorf("halogen: %s has the name of the %s resource nested under its records, whose routes its own would clash with: give NewLens another", owner, list.lens.name))
			}
		}
	}

	return problems
}

func (r *resource) lensItems(ctx context.Context, base, active string) ([]schema.SubNavigationItem, error) {
	var items []schema.SubNavigationItem
	for _, lens := range r.lenses {
		allowed, err := lens.visibleFor.Allows(ctx)
		if err != nil {
			return nil, err
		}
		if !allowed {
			continue
		}
		path := lensPath(r.labels.Slug, lens.name)
		item := schema.SubNavigationItem{Label: message(ctx, lens.label, lens.labelKey), Icon: lens.icon, URL: base + "/" + path}
		if path == active {
			item.IsActive = new(true)
		}
		items = append(items, item)
	}

	return items, nil
}

// The list and its lenses, which a cluster's sub-navigation has among its own items.
func (r *resource) listItems(ctx context.Context, base string) ([]schema.SubNavigationItem, error) {
	lenses, err := r.lensItems(ctx, base, r.listPath())
	if err != nil || len(lenses) == 0 {
		return nil, err
	}
	own := r.navigationItem(ctx, base)
	list := schema.SubNavigationItem{Label: own.Label, Icon: own.Icon, URL: own.URL}
	if r.lens == nil {
		list.IsActive = new(true)
	}

	return append([]schema.SubNavigationItem{list}, lenses...), nil
}

func (l *lens) heading(ctx context.Context) *schema.PageHeading {
	label := message(ctx, l.label, l.labelKey)

	return &schema.PageHeading{Title: &label, Breadcrumb: &label}
}

// Each lens has its own routes: its name as a parameter would be as specific as a record's fixed segments.
func (p *panel) lensRoutes(route *routing.Router, listed *resource) {
	for _, list := range listed.resolved.lensLists {
		name := list.lens.name
		pages := &resourcePages{panel: p, resource: list}
		route.Prefix("/" + lensesSegment + "/" + name).Name(lensesSegment + "." + name + ".").Group(func(route *routing.Router) {
			p.listRoutes(route, pages)
			part, bulk := reading(route), pages.resolving((*resourcePages).bulkAction)
			part.Post("/bulk-actions/{action}/"+formStateSegment, modalState(bulk)).Name("bulk-actions.form-state")
			part.Get("/bulk-actions/{action}/fields/{field}/options", modalOptions(bulk)).Name("bulk-actions.fields.options")
			optionFormRoutes(route, "/bulk-actions/{action}/fields/{field}", modalOptionForm(bulk), "bulk-actions.")
			part.Get("/filters/{filter}/fields/{field}/options", pages.resolving((*resourcePages).filterFieldOptions)).Name("filters.fields.options")
			// A fixed segment would be as specific as /{record}/expansion.
			route.Where("exports", routing.In(exportsRoute)).
				Get("/{exports}/{file}", pages.transferHandler(false, bind.BuiltinExport)((*resource).downloadExport)).Name(exportsRoute + ".show")
		})
	}
}
