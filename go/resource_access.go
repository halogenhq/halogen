package halogen

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/users"
)

// PanelAbility is an ability that a panel checks: what it guards, and the
// policy ability that decides it.
type PanelAbility struct {
	// Subject is the slug of the resource or the page that it guards.
	Subject string
	// Page is whether it guards a page.
	Page bool
	PolicyAbility
}

type abilityCheck struct {
	ability PanelAbility
	check   users.Ability
}

// Abilities lists the policy checks made by the panel's resources and pages.
func (p *Panel[U]) Abilities() []PanelAbility {
	return p.engine.abilities()
}

func (p *panel) abilities() []PanelAbility {
	var result []PanelAbility
	for _, item := range p.abilityChecks() {
		result = append(result, item.ability)
	}
	return result
}

// Allows evaluates a listed ability for user, after the panel's AuthorizeFunc
// hooks, returning nil for an unknown or record-specific check.
func (p *Panel[U]) Allows(ctx context.Context, user *U, ability PanelAbility) (*bool, error) {
	if ability.TakesRecord {
		return nil, nil
	}
	for _, item := range p.engine.abilityChecks() {
		if item.ability == ability {
			held := users.Held(user)
			allowed, err := isAllowed(p.engine.granted(ctx, held, ability.PolicyAbility, func() error { return item.check(ctx, held) }))
			return &allowed, err
		}
	}
	return nil, nil
}

func (p *panel) abilityChecks() []abilityCheck {
	var result []abilityCheck
	for _, res := range p.resources {
		result = append(result, res.resourceChecks()...)
	}
	for _, pg := range p.pages {
		result = append(result, abilityCheck{PanelAbility{Subject: pg.path(), Page: true, PolicyAbility: pg.ability()}, pg.ownAccess})
	}
	for _, pg := range p.customPages {
		result = append(result, abilityCheck{PanelAbility{Subject: pg.slug, Page: true, PolicyAbility: pg.ability()}, pg.ownAuthorize})
	}
	return result
}

// AccessAbility names the page's access check in the panel inventory.
func (pg *Page[D, U]) AccessAbility(name string) *Page[D, U] {
	pg.engine.abilityName = name

	return pg
}

func (pg *schemaPage) ability() PolicyAbility {
	name := pg.abilityName
	if name == "" {
		name = pg.title + "::authorize"
	}

	return PolicyAbility{Name: name}
}

func (c *customPage) ability() PolicyAbility {
	return PolicyAbility{Name: c.component + "Page::authorize"}
}

// The record is nil for an ability that takes none, and the user for a guest.
type policyAbility func(ctx context.Context, user auth.Authenticatable, record any) error

// A host's Policy as the engine asks it, each ability nil where the host leaves it out.
type resourcePolicy struct {
	// A pointer to the host's Policy, which the resource's lenses and the relation managers of its model share.
	declared any

	guestViewAny, guestView policyAbility

	viewAny, create, export, imports, shareViews, reorder                                 policyAbility
	view, update, delete, restore, forceDelete, viewActivity, discuss, moderateDiscussion policyAbility
	revokeAIAccess                                                                        policyAbility

	// The host's functions by their abilities' names, which halogen:doctor names.
	functions map[string]any
}

func policyOf[M any, U auth.Authenticatable](policy Policy[M, U]) resourcePolicy {
	return resourcePolicy{
		declared:           &policy,
		guestViewAny:       abilityOver(policy.GuestViewAny),
		guestView:          recordAbilityOver(policy.GuestView),
		viewAny:            abilityOver(policy.ViewAny),
		create:             abilityOver(policy.Create),
		export:             abilityOver(policy.Export),
		imports:            abilityOver(policy.Import),
		shareViews:         abilityOver(policy.ShareViews),
		reorder:            abilityOver(policy.Reorder),
		view:               recordAbilityOver(policy.View),
		update:             recordAbilityOver(policy.Update),
		delete:             recordAbilityOver(policy.Delete),
		restore:            recordAbilityOver(policy.Restore),
		forceDelete:        recordAbilityOver(policy.ForceDelete),
		viewActivity:       recordAbilityOver(policy.ViewActivity),
		discuss:            recordAbilityOver(policy.Discuss),
		moderateDiscussion: recordAbilityOver(policy.ModerateDiscussion),
		revokeAIAccess:     recordAbilityOver(policy.RevokeAIAccess),
		functions: map[string]any{
			"view_any": policy.ViewAny, "create": policy.Create, "view": policy.View, "update": policy.Update,
			"delete": policy.Delete, "restore": policy.Restore, "force_delete": policy.ForceDelete,
			"export": policy.Export, "import": policy.Import, "reorder": policy.Reorder,
		},
	}
}

func abilityOver[U any, A ~func(ctx context.Context, user *U) error](ability func() A) policyAbility {
	if ability == nil {
		return nil
	}

	return func(ctx context.Context, user auth.Authenticatable, _ any) error {
		return ability()(ctx, users.As[U](user))
	}
}

func recordAbilityOver[M, U any, A ~func(ctx context.Context, user *U) error](ability func(record *M) A) policyAbility {
	if ability == nil {
		return nil
	}

	return func(ctx context.Context, user auth.Authenticatable, record any) error {
		return ability(rows.As[M](record))(ctx, users.As[U](user))
	}
}

// As auth.Authorize does, it denies a guest before the ability runs. Nothing asks without an ability.
func (r *resource) asks(ctx context.Context, name string, ability policyAbility, record any) error {
	if ability == nil {
		return nil
	}
	user := r.users.Current(ctx)
	if user == nil {
		return auth.Allow(false)
	}

	ask := func() error {
		return granted(ctx, user, r.ability(name, record != nil), func(ctx context.Context, user auth.Authenticatable) error {
			return ability(ctx, user, record)
		})
	}
	if record != nil {
		return ask()
	}

	return decidedOnce(ctx, r.policy.declared, user, name, ask)
}

// An ability outside the panel's inventory asks none of its AuthorizeFunc hooks.
func (r *resource) asksAlone(ctx context.Context, ability policyAbility, record any) error {
	user := r.users.Current(ctx)
	if user == nil {
		return auth.Allow(false)
	}

	return ability(ctx, user, record)
}

func (r *resource) ability(name string, takesRecord bool) PolicyAbility {
	return PolicyAbility{Name: r.model.Type().Name() + "Policy::" + name, TakesRecord: takesRecord}
}

// A store's policy may leave out the abilities that its pages and actions don't need.
func (r *resource) resourceChecks() []abilityCheck {
	var result []abilityCheck
	list := func(name string, takesRecord bool, check users.Ability) {
		result = append(result, abilityCheck{PanelAbility{Subject: r.labels.Slug, PolicyAbility: r.ability(name, takesRecord)}, check})
	}
	add := func(name string, ability policyAbility) {
		list(name, false, func(ctx context.Context, user auth.Authenticatable) error { return ability(ctx, user, nil) })
	}
	addForRecord := func(name string) { list(name, true, nil) }
	if r.policy.viewAny != nil {
		add("view_any", r.policy.viewAny)
	}
	if r.policy.create != nil {
		add("create", r.policy.create)
	}
	if r.policy.view != nil {
		addForRecord("view")
	}
	if r.policy.update != nil {
		addForRecord("update")
	}
	if r.policy.delete != nil {
		addForRecord("delete")
	}
	if r.hasSoftDeletes() {
		addForRecord("restore")
		addForRecord("force_delete")
	}
	if r.export != nil {
		add("export", func(ctx context.Context, user auth.Authenticatable, _ any) error {
			if err := r.policy.viewAny(ctx, user, nil); err != nil {
				return err
			}
			if r.policy.export != nil {
				return r.policy.export(ctx, user, nil)
			}
			return nil
		})
	}
	if r.imports != nil {
		check := r.policy.imports
		if check == nil {
			check = r.policy.create
			if r.imports.UpdateOnly {
				check = r.policy.viewAny
			}
		}
		add("import", check)
	}
	if r.list.Reorder != nil {
		add("reorder", r.policy.reorder)
	}
	return result
}

// CurrentPanel returns the panel that serves ctx's request, or whose request
// dispatched ctx's job, and nil elsewhere, such as in a command.
func (Typed[U]) CurrentPanel(ctx context.Context) *Panel[U] {
	panel, err := servingPanel(ctx)
	if err != nil || panel == nil || panel.users != users.Of[U]() {
		return nil
	}

	return &Panel[U]{panel}
}
