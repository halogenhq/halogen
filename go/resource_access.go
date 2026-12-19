package halogen

import (
	"cmp"
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/users"
)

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

	// The host's functions by their abilities' names, which halogen:doctor lists when they are set.
	functions map[string]any
	// The Policy's Owner, which names its abilities, "" for the model's.
	owner string
}

func policyOf[M any, U auth.Authenticatable](policy Policy[M, U]) resourcePolicy {
	return resourcePolicy{
		owner:              policy.Owner,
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
		return users.Granted(ctx, user, r.abilityName(name), record != nil, func() error { return ability(ctx, user, record) })
	}
	if record != nil {
		return ask()
	}

	return decidedOnce(ctx, r.policy.declared, user, name, ask)
}

// A resource's abilities are named for its Policy's Owner, as Rust's are for its policy type, whatever function decides
// each, and the Owner is the model's policy, PostPolicy for a Post, unless set.
func (r *resource) abilityName(ability string) string {
	name, _ := names.Ability(r.policyOwner(), ability)

	return name
}

func (r *resource) policyOwner() string {
	return cmp.Or(r.policy.owner, names.UpperCamel(bind.TypeName(r.model.Type()))+"Policy")
}

// A store's policy may leave out the abilities that its pages and actions don't need. Export and import are listed for a
// resource that exports or imports, and the other optional abilities once the policy sets them.
func (r *resource) listPolicy(list *abilityList) {
	named := func(name string) string {
		named := r.abilityName(name)
		if named != "" {
			list.policies = append(list.policies, policyName{named, r, r.policy.owner == ""})
		}

		return named
	}
	user := func(name string, set bool, check users.Check) {
		if set {
			list.add(users.NamedCheck(named(name), check))
		}
	}
	asked := func(name string, ability policyAbility) {
		user(name, ability != nil, func(ctx context.Context) error { return r.asks(ctx, name, ability, nil) })
	}
	record := func(name string, ability policyAbility) {
		if ability != nil {
			list.add(users.NamedRecord(named(name), nil))
		}
	}
	asked("view_any", r.policy.viewAny)
	asked("create", r.policy.create)
	record("view", r.policy.view)
	record("update", r.policy.update)
	record("delete", r.policy.delete)
	if r.hasSoftDeletes() {
		record("restore", r.policy.restore)
		record("force_delete", r.policy.forceDelete)
	}
	user("export", r.resolved.export != nil, r.authorizeExport)
	user("import", r.resolved.imports != nil, r.authorizeImport)
	if r.resolved.list.Reorder != nil {
		asked("reorder", r.policy.reorder)
	}
	asked("share_views", r.policy.shareViews)
	record("view_activity", r.policy.viewActivity)
	record("discuss", r.policy.discuss)
	record("moderate_discussion", r.policy.moderateDiscussion)
	record("revoke_ai_access", r.policy.revokeAIAccess)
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
