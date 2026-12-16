package halogen

import (
	"context"
	"reflect"

	"go.laravel.com/auth"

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
		if source, ok := pg.(checkedPage); ok {
			result = append(result, source.pageCheck())
		}
	}
	for _, pg := range p.customPages {
		result = append(result, abilityCheck{PanelAbility{Subject: pg.slug, Page: true, PolicyAbility: pg.ability()}, pg.ownAuthorize})
	}
	return result
}

// AccessAbility names the page's access check in the panel inventory.
func (pg *Page[D, U]) AccessAbility(name string) *Page[D, U] { pg.abilityName = name; return pg }

type checkedPage interface {
	pageCheck() abilityCheck
}

func (pg *Page[D, U]) pageCheck() abilityCheck {
	return abilityCheck{PanelAbility{Subject: pg.path(), Page: true, PolicyAbility: pg.ability()}, users.AbilityOf(pg.access())}
}

func (pg *Page[D, U]) ability() PolicyAbility {
	name := pg.abilityName
	if name == "" {
		name = pg.title + "::authorize"
	}

	return PolicyAbility{Name: name}
}

func (c *customPage) ability() PolicyAbility {
	return PolicyAbility{Name: c.component + "Page::authorize"}
}

func (r *Resource[M, U]) ability(name string, takesRecord bool) PolicyAbility {
	return PolicyAbility{Name: reflect.TypeFor[M]().Name() + "Policy::" + name, TakesRecord: takesRecord}
}

// A store's policy may leave out the abilities that its pages and actions don't need.
func (r *Resource[M, U]) resourceChecks() []abilityCheck {
	var result []abilityCheck
	add := func(name string, check auth.Ability[U]) {
		result = append(result, abilityCheck{PanelAbility{Subject: r.labels.Slug, PolicyAbility: r.ability(name, check == nil)}, users.AbilityOf(check)})
	}
	if r.policy.ViewAny != nil {
		add("view_any", r.policy.ViewAny())
	}
	if r.policy.Create != nil {
		add("create", r.policy.Create())
	}
	if r.policy.View != nil {
		add("view", nil)
	}
	if r.policy.Update != nil {
		add("update", nil)
	}
	if r.policy.Delete != nil {
		add("delete", nil)
	}
	if r.hasSoftDeletes() {
		add("restore", nil)
		add("force_delete", nil)
	}
	if r.export != nil {
		add("export", func(ctx context.Context, user *U) error {
			if err := r.policy.ViewAny()(ctx, user); err != nil {
				return err
			}
			if r.policy.Export != nil {
				return r.policy.Export()(ctx, user)
			}
			return nil
		})
	}
	if r.imports != nil {
		check := r.policy.Import
		if check == nil {
			check = r.policy.Create
			if r.imports.UpdateOnly {
				check = r.policy.ViewAny
			}
		}
		add("import", check())
	}
	if r.list.Reorder != nil {
		add("reorder", r.policy.Reorder())
	}
	return result
}

// CurrentPanel returns the panel serving this request, or nil outside its context.
func CurrentPanel[U auth.Authenticatable](ctx context.Context) *Panel[U] {
	panel, ok := ctx.Value(panelKey{}).(*panel)
	if !ok || panel.users != users.Of[U]() {
		return nil
	}

	return &Panel[U]{panel}
}
