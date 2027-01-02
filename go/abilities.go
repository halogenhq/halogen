package halogen

import (
	"context"
	"fmt"
	"maps"
	"reflect"
	"slices"
	"strings"

	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/users"
)

// AbilitySubject is what an ability that a panel checks guards.
type AbilitySubject int

// The subjects of a panel's abilities.
const (
	// AbilitySubjectPanel is the panel itself: its access, its second
	// factors' actions, its navigation, its user menu, its render hooks, the
	// widgets that it adds to its home dashboard, its Activity page and its
	// assistant.
	AbilitySubjectPanel AbilitySubject = iota
	// AbilitySubjectResource is a resource: its policy, its record pages,
	// its actions, the abilities of its form, table, infolist and widgets,
	// and its relation managers'.
	AbilitySubjectResource
	// AbilitySubjectPage is a schema page, a custom page or a dashboard,
	// with its actions' and its form's abilities.
	AbilitySubjectPage
)

// PanelAbility is an ability that a panel checks: what it guards, and the
// ability that decides it.
type PanelAbility struct {
	// Subject is what it guards.
	Subject AbilitySubject
	// Slug is the slug that the panel serves the resource or the page at,
	// such as posts or website/settings, "" for the panel and its home
	// dashboard.
	Slug string
	// Label is the subject's label in the request's locale, which a
	// permissions editor groups the abilities by: the panel's brand name, a
	// resource's plural model label or a page's title.
	Label string
	PolicyAbility
}

// Abilities lists every ability that the panel checks, once each, in the
// panel's order, its plugins' among them: the panel's own first, then each
// resource's, then each page's. A resource lists the abilities of its
// policy that its pages, writes and built-in actions call, as view_any,
// create, view, update, delete, and restore and force_delete for one that
// soft-deletes its records, those of the features it has, as export, and
// the optional ones that its policy sets, as ShareViews; then its record
// pages' VisibleFor and SubmitFor, its actions' own Authorize and the
// abilities of its form, table, infolist, widgets and relation managers,
// each manager's export and import among them, by the names of its related
// resource's policy. A page lists the ability that lets a user open it, and
// its actions' and its form's. A permissions editor lists them, grouped by
// their Label, and AuthorizeFunc answers for them. A plain function, which
// package ability doesn't declare, has no name, and isn't listed.
func (p *Panel[U]) Abilities(ctx context.Context) []PanelAbility {
	listed := p.engine.abilityChecks()
	abilities := make([]PanelAbility, len(listed))
	for i, check := range listed {
		abilities[i] = check.ability(ctx)
	}

	return abilities
}

// Allows evaluates ability, one that Abilities lists, for user, after the
// panel's AuthorizeFunc hooks, and returns nil for one that takes a record,
// which only a record tells, and for one that the panel doesn't check.
func (p *Panel[U]) Allows(ctx context.Context, user *U, ability PanelAbility) (*bool, error) {
	if ability.TakesRecord {
		return nil, nil
	}
	for _, check := range p.engine.abilityChecks() {
		if check.is(ability) && !check.TakesRecord {
			ctx := context.WithValue(p.engine.users.With(ctx, users.Held(user)), panelKey{}, p.engine)
			allowed, err := check.Allows(ctx)
			return &allowed, err
		}
	}

	return nil, nil
}

type abilityCheck struct {
	subject AbilitySubject
	slug    string
	label   func(ctx context.Context) string
	*users.Named
}

func (c abilityCheck) ability(ctx context.Context) PanelAbility {
	return PanelAbility{Subject: c.subject, Slug: c.slug, Label: c.label(ctx), PolicyAbility: PolicyAbility{Name: c.Name, TakesRecord: c.TakesRecord}}
}

func (c abilityCheck) is(ability PanelAbility) bool {
	return c.subject == ability.Subject && c.slug == ability.Slug && c.Name == ability.Name
}

func (c abilityCheck) same(other abilityCheck) bool {
	return c.subject == other.subject && c.slug == other.slug && c.Name == other.Name
}

// What a panel lists, each subject's abilities under the subject that of sets before them, and the declarations that
// name nothing or name another's ability.
type abilityList struct {
	subject  AbilitySubject
	slug     string
	label    func(ctx context.Context) string
	checks   []abilityCheck
	declared map[string]*ability.Declaration
	problems []error
	reported map[*ability.Declaration]bool
	policies []policyName
	// The names of every action that the panel declares, by the slug of what declares it.
	actionNames map[string][]string
	// The panel's resource of a model, whose policy decides the export and the import of a relation manager of it.
	resourceOf func(model reflect.Type) (*resource, bool)
}

// A name that a resource's policy goes by, from its Owner or else its model's, which two different policies share
// only by an Owner that both set.
type policyName struct {
	name      string
	resource  *resource
	defaulted bool
}

func (l *abilityList) of(subject AbilitySubject, slug string, label func(ctx context.Context) string) {
	l.subject, l.slug, l.label = subject, slug, label
}

// An ability without a name is listed nowhere, and each subject lists an ability once, where it first shows.
func (l *abilityList) add(abilities ...*users.Named) {
	for _, named := range abilities {
		if named != nil && named.Declared != nil {
			l.declare(named.Declared)
		}
		if named == nil || named.Name == "" {
			continue
		}
		check := abilityCheck{subject: l.subject, slug: l.slug, label: l.label, Named: named}
		if !slices.ContainsFunc(l.checks, check.same) {
			l.checks = append(l.checks, check)
		}
	}
}

// A grant of a name that a model's policy takes by default would answer another check too, of a policy that a clone
// doesn't share or of an ability that ability.New declares, so the defaulted name refuses both. One Owner that two
// policies set shares them on purpose.
func (l *abilityList) policyProblems() []error {
	var problems []error
	pairs, declared := map[[2]*resource]bool{}, map[*resource]bool{}
	for _, defaulted := range l.policies {
		if !defaulted.defaulted {
			continue
		}
		r, owner := defaulted.resource, ownerOf(defaulted.name)
		for _, other := range l.policies {
			if other.name != defaulted.name || other.resource.policy.declared == r.policy.declared || pairs[[2]*resource{r, other.resource}] {
				continue
			}
			pairs[[2]*resource{r, other.resource}], pairs[[2]*resource{other.resource, r}] = true, true
			problems = append(problems, fmt.Errorf("its %s and %s resources' policies both go by %s, which the %s resource's takes from its model: give each policy an Owner of its own, or both the same Owner to share their grants", r.labels.Slug, other.resource.labels.Slug, owner, r.labels.Slug))
		}
		if _, ok := l.declared[defaulted.name]; ok && !declared[r] {
			declared[r] = true
			problems = append(problems, fmt.Errorf("its %s resource's policy goes by %s, which it takes from its model, and an ability that ability.New declares does too: give the policy an Owner", r.labels.Slug, owner))
		}
	}

	return problems
}

func ownerOf(name string) string {
	owner, _, _ := strings.Cut(name, "::")

	return owner
}

// One declaration is one ability wherever it's used, so two of one name would answer one grant with two checks.
func (l *abilityList) declare(declared *ability.Declaration) {
	if l.reported[declared] {
		return
	}
	switch first, ok := l.declared[declared.Name]; {
	case declared.Problem != nil:
		l.problems = append(l.problems, fmt.Errorf("its ability %q, %q names nothing: %w: declare an owner of an ASCII letter, then ASCII letters, digits and underscores, and a method in snake case, as ability.New(\"PostPolicy\", \"view_fee\", ..)", declared.Owner, declared.Method, declared.Problem))
	case ok && first != declared:
		l.problems = append(l.problems, fmt.Errorf("two of its abilities declare %s, each with a check of its own: declare it once, and pass that ability wherever it decides", declared.Name))
	case !ok:
		l.declared[declared.Name] = declared
		return
	default:
		return
	}
	l.reported[declared] = true
}

func (l *abilityList) ability(ability *bind.Ability) {
	if ability != nil {
		l.add(ability.Checks...)
	}
}

func (l *abilityList) inputs(inputs []bind.Input) {
	for _, input := range inputs {
		l.ability(input.VisibleFor)
		l.ability(input.EditableFor)
		if input.Tags != nil {
			l.ability(input.Tags.NewFor)
		}
		if input.RelatedValue != nil {
			l.add(input.RelatedValue.Abilities()...)
		}
		if input.Items != nil {
			for _, kind := range input.Items.Kinds {
				l.inputs(kind.Inputs)
			}
		}
	}
}

func (l *abilityList) adjustments(adjustments []bind.Adjustment) {
	for _, adjustment := range adjustments {
		l.ability(adjustment.VisibleFor)
		for _, header := range adjustment.Header {
			if header.URL != nil {
				l.action(header.URL)
			}
		}
	}
}

func (l *abilityList) entries(entries []bind.Entry) {
	for _, entry := range entries {
		l.ability(entry.VisibleFor)
	}
}

func (l *abilityList) form(form bind.Form) {
	l.inputs(form.Inputs)
	l.adjustments(form.Adjustments)
	l.entries(form.Entries)
	l.formActions(form.Actions)
}

func (l *abilityList) formActions(actions []bind.FormAction) {
	for _, action := range actions {
		l.add(action.Check)
	}
}

func (l *abilityList) actions(items []bind.ActionItem) {
	for _, action := range bind.Actions(items) {
		l.action(action)
	}
}

func (l *abilityList) action(action *bind.Action) {
	l.actionNames[l.slug] = append(l.actionNames[l.slug], action.Schema.Name)
	l.add(action.Check)
	l.inputs(action.Inputs)
	l.adjustments(action.Adjustments)
	if action.Content != nil {
		l.entries(action.Content.Entries)
		l.adjustments(action.Content.Adjustments)
	}
	for _, footer := range action.Footers {
		l.action(footer)
	}
}

func (l *abilityList) widgets(widgets []bind.Widget) {
	for _, widget := range widgets {
		l.add(widget.Visible)
	}
}

func (l *abilityList) table(table bind.Table) {
	for _, column := range slices.Sorted(maps.Keys(table.VisibleFor)) {
		l.ability(table.VisibleFor[column])
	}
	for _, filter := range table.Filters {
		l.ability(filter.VisibleFor)
	}
	for _, tab := range table.Tabs {
		l.ability(tab.VisibleFor)
	}
	for _, adjustment := range table.Adjustments {
		l.inputs(adjustment.Fields)
		l.adjustments(adjustment.Form)
	}
}

func (p *panel) abilityChecks() []abilityCheck {
	return p.listAbilities().checks
}

func (p *panel) abilityProblems() []error {
	list := p.listAbilities()
	problems := append(list.problems, list.policyProblems()...)
	for i, problem := range problems {
		problems[i] = callsite.Within("halogen: the "+p.id+" panel", problem)
	}

	return problems
}

func (p *panel) listAbilities() *abilityList {
	list := &abilityList{
		subject: AbilitySubjectPanel, label: func(context.Context) string { return p.brandName },
		declared: map[string]*ability.Declaration{}, reported: map[*ability.Declaration]bool{}, resourceOf: p.resourceOf, actionNames: map[string][]string{},
	}
	list.add(p.access, p.activity.page, p.activity.export)
	if p.accountDeletion != nil {
		list.add(p.accountDeletion.ability)
	}
	if p.factors != nil {
		for _, provider := range p.factors.Providers() {
			for _, action := range p.factorActions[provider.ID()] {
				list.action(action)
			}
		}
	}
	for _, item := range p.shell.items {
		list.add(item.Visible)
	}
	p.listMenu(list, slices.Concat(p.shell.menu...), p.shell.menuActions)
	p.listMenu(list, p.tenantOptions.menuItems, p.tenantOptions.menuActions)
	for _, hook := range p.renderHooks {
		list.add(hook.visible)
	}
	list.widgets(p.boundWidgets)
	if assistant := p.ai.assistant; assistant != nil {
		list.add(assistant.VisibleFor, assistant.ShareScreens)
		list.widgets(p.ai.widgets)
	}
	for _, res := range p.resources {
		list.of(AbilitySubjectResource, res.labels.Slug, func(ctx context.Context) string { return res.labels.In(ctx).PluralModelLabel })
		res.listAbilities(list)
	}
	for _, d := range p.dashboards {
		list.of(AbilitySubjectPage, strings.TrimPrefix(d.path(), "/"), d.pageTitle)
		list.add(d.visibleFor)
		list.form(d.form)
		list.widgets(d.boundWidgets)
		list.actions(d.boundActions)
	}
	for _, pg := range slices.DeleteFunc([]*schemaPage{p.profile, p.tenantOptions.registration, p.tenantOptions.profile}, func(pg *schemaPage) bool { return pg == nil }) {
		pg.listAbilities(list)
	}
	for _, pg := range p.pages {
		pg.listAbilities(list)
	}
	for _, c := range p.customPages {
		list.of(AbilitySubjectPage, c.slug, c.title)
		list.add(c.opens)
		list.actions(c.bound)
		for _, handler := range c.handlers {
			list.add(handler.authorize)
		}
	}

	return list
}

func (p *panel) listMenu(list *abilityList, items []*bind.MenuItem, actions map[*bind.MenuItem]*bind.Action) {
	for _, item := range items {
		list.add(item.Visible)
		if action := actions[item]; action != nil {
			list.action(action)
		}
	}
}

func (r *resource) listAbilities(list *abilityList) {
	r.listPolicy(list)
	for _, page := range r.recordPages() {
		list.add(page.visibleFor, page.submitFor)
		page.listContent(list)
	}
	r.listComponents(list)
	for _, lens := range r.resolved.lensLists {
		list.add(lens.lens.visibleFor)
		list.table(lens.resolved.list)
	}
	// A relation page of the sub-navigation is a manager too.
	for _, managed := range r.relationManagers() {
		list.relationManager(managed.manager)
	}
}

// A manager's export and import ask the policy of the panel's resource of its records, by that policy's names. A
// manager over a nested resource checks what that resource does, which lists its own.
func (l *abilityList) relationManager(m *relationManager) {
	if m.nested != nil {
		return
	}
	l.actions(m.headerSet)
	for _, related := range slices.SortedFunc(maps.Keys(m.bound), func(a, b *resource) int { return strings.Compare(a.labels.Slug, b.labels.Slug) }) {
		m.bound[related].listComponents(l)
	}
	related, ok := l.resourceOf(m.relatedModel())
	if !ok {
		return
	}
	inner := m.unbound(related)
	if inner == nil {
		return
	}
	if inner.resolved.export != nil {
		l.add(users.NamedCheck(inner.abilityName("export"), inner.authorizeExport))
	}
	if inner.resolved.imports != nil {
		l.add(users.NamedCheck(inner.abilityName("import"), inner.authorizeImport))
	}
}

func (r *resource) listComponents(list *abilityList) {
	for _, items := range r.resolved.actions.bound {
		list.actions(items)
	}
	list.formActions(r.resolved.actions.form)
	list.inputs(r.resolved.inputs)
	list.adjustments(r.resolved.adjustments)
	for _, button := range r.resolved.saveButtons {
		list.ability(button.VisibleFor)
	}
	list.entries(r.resolved.entries.form)
	if infolist := r.resolved.entries.infolist; infolist != nil {
		list.entries(infolist.Entries)
		list.adjustments(infolist.Adjustments)
	}
	list.table(r.resolved.list)
	list.widgets(r.widgets.boundHeader)
	list.widgets(r.widgets.boundFooter)
}

func (pg *schemaPage) listAbilities(list *abilityList) {
	list.of(AbilitySubjectPage, pg.path(), pg.pageTitle)
	list.add(pg.opens, pg.submitAccess, pg.moderators)
	pg.listContent(list)
}

func (pg *schemaPage) listContent(list *abilityList) {
	list.inputs(pg.inputs)
	list.adjustments(pg.adjustments)
	list.entries(pg.entries)
	list.formActions(pg.formActions)
	list.actions(pg.boundHeader)
	for _, widgets := range pg.boundWidgets {
		list.widgets(widgets)
	}
}
