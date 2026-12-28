package permissions

import (
	"context"
	"maps"
	"slices"
	"strings"

	spatie "github.com/spatie/laravel-permission-go"
	"go.laravel.com/auth"
	"go.laravel.com/lang"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

// abilities is a role's matrix: the names of the abilities that it grants,
// which Spatie keeps as the role's permissions, among those that the panel
// checks. An editor checks only the names that they hold, which Options
// leaves enabled and the panel refuses the others of, and a save keeps
// whatever else the role grants: the names that the editor lacks, and those
// that the panel no longer checks until an editor who holds one removes it.
type abilities[U auth.Authenticatable] struct {
	plugin *Plugin[U]
}

// Load returns the names that each role grants.
func (a abilities[U]) Load(ctx context.Context, records []*Role) ([][]string, error) {
	loaded := make([][]string, len(records))
	for i, role := range records {
		names, err := a.granted(ctx, role)
		if err != nil {
			return nil, err
		}
		loaded[i] = names
	}

	return loaded, nil
}

// granted returns the names that role grants, sorted, none for a role that a
// create hasn't saved yet.
func (a abilities[U]) granted(ctx context.Context, role *Role) ([]string, error) {
	if role == nil || role.ID == 0 {
		return []string{}, nil
	}
	permissions, err := spatie.From(ctx).RolePermissions(ctx, spatie.ID(role.ID), a.plugin.panel.ID())
	if err != nil {
		return nil, err
	}
	names := make([]string, len(permissions))
	for i, permission := range permissions {
		names[i] = permission.Name
	}
	slices.Sort(names)

	return names, nil
}

// Save writes the difference between what the role grants and value, among
// the names that the editor holds, and keeps the rest.
func (a abilities[U]) Save(ctx context.Context, record *Role, value []string, _ *form.Save) (*form.Change, error) {
	stored, err := a.granted(ctx, record)
	if err != nil {
		return nil, err
	}
	found, err := a.plugin.grantsOf(ctx, auth.User[U](ctx))
	if err != nil {
		return nil, err
	}
	sent := map[string]bool{}
	for _, name := range value {
		sent[name] = true
	}
	var give, take []spatie.Ref
	kept := map[string]bool{}
	for _, name := range stored {
		if sent[name] || !found.holds(name) {
			kept[name] = true
		} else {
			take = append(take, spatie.Name(name))
		}
	}
	registrar, guard := spatie.From(ctx), a.plugin.panel.ID()
	for _, name := range slices.Sorted(maps.Keys(sent)) {
		if kept[name] {
			continue
		}
		if _, err := registrar.FindOrCreatePermission(ctx, name, guard); err != nil {
			return nil, err
		}
		give, kept[name] = append(give, spatie.Name(name)), true
	}
	if len(give)+len(take) == 0 {
		return nil, nil
	}
	if len(give) > 0 {
		if err := registrar.GivePermissionToRole(ctx, spatie.ID(record.ID), guard, give...); err != nil {
			return nil, err
		}
	}
	if len(take) > 0 {
		if err := registrar.RevokePermissionFromRole(ctx, spatie.ID(record.ID), guard, take...); err != nil {
			return nil, err
		}
	}

	return &form.Change{Old: stored, New: slices.Sorted(maps.Keys(kept))}, nil
}

// Options returns the matrix's options for record, nil on create: the
// panel's abilities grouped by what they guard, in the panel's order, each
// name once, in the first group that lists it, then the names that record
// grants and the panel no longer checks. The names that the editor doesn't
// hold are disabled.
func (a abilities[U]) Options(ctx context.Context, record *Role) (schema.CheckboxListOptions, error) {
	var options schema.CheckboxListOptions
	stored, err := a.granted(ctx, record)
	if err != nil {
		return options, err
	}
	found, err := a.plugin.grantsOf(ctx, auth.User[U](ctx))
	if err != nil {
		return options, err
	}
	listed := map[string]bool{}
	checked := a.plugin.panel.Abilities(ctx)
	policies := policiesOf(checked)
	option := func(name, own string) schema.SelectOption {
		listed[name] = true
		if !found.holds(name) {
			options.DisabledOptions = append(options.DisabledOptions, name)
		}
		return schema.SelectOption{Value: name, Label: policies.label(ctx, name, own), Description: new(name)}
	}
	var last *guarded
	for _, ability := range checked {
		if listed[ability.Name] {
			continue
		}
		at := guardedBy(ability)
		if last == nil || *last != at {
			last = &at
			options.OptionGroups = append(options.OptionGroups, schema.OptionGroup{Label: str.UpperFirst(ability.Label)})
		}
		group := &options.OptionGroups[len(options.OptionGroups)-1]
		group.Options = append(group.Options, option(ability.Name, policies.owners[at]))
	}
	stale := schema.OptionGroup{Label: lang.Get(ctx, "No longer checked")}
	for _, name := range stored {
		if !listed[name] {
			stale.Options = append(stale.Options, option(name, ""))
		}
	}
	if len(stale.Options) > 0 {
		options.OptionGroups = append(options.OptionGroups, stale)
	}

	return options, nil
}

// The words of the methods that most policies declare, under their own policy's heading and under another. Only a page's
// own form has the last.
var usual = map[string][2]string{
	"view_any":         {"List", "List :subject"},
	"view":             {"View", "View :subject"},
	"create":           {"Create", "Create :subject"},
	"update":           {"Edit", "Edit :subject"},
	"delete":           {"Delete", "Delete :subject"},
	"restore":          {"Restore", "Restore :subject"},
	"force_delete":     {"Delete permanently", "Delete :subject permanently"},
	"export":           {"Export", "Export :subject"},
	"import":           {"Import", "Import :subject"},
	"reorder":          {"Reorder", "Reorder :subject"},
	"share_views":      {"Share views", "Share views of :subject"},
	"authorize_submit": {"Save", "Save"},
}

type guarded struct {
	subject halogen.AbilitySubject
	slug    string
}

func guardedBy(ability halogen.PanelAbility) guarded { return guarded{ability.Subject, ability.Slug} }

type policies struct {
	// A resource's or a page's own policy decides the first of its abilities.
	owners map[guarded]string
	labels map[string]string
}

func policiesOf(abilities []halogen.PanelAbility) policies {
	found := policies{owners: map[guarded]string{}, labels: map[string]string{}}
	for _, ability := range abilities {
		at := guardedBy(ability)
		if _, seen := found.owners[at]; seen || at.subject == halogen.AbilitySubjectPanel {
			continue
		}
		owner, method, _ := strings.Cut(ability.Name, "::")
		found.owners[at] = owner
		if _, labelled := found.labels[owner]; !labelled && usual[method][0] != "" {
			found.labels[owner] = ability.Label
		}
	}

	return found
}

// "Edit" for PostPolicy::update under the posts and "Edit posts" elsewhere, "Publish post" for PublishPost::authorize and
// "View cost" for PostPolicy::view_cost.
func (p policies) label(ctx context.Context, name, own string) string {
	owner, method, named := strings.Cut(name, "::")
	words, isUsual := usual[method]
	switch {
	case !named:
		return name
	case isUsual && owner == own:
		return lang.Get(ctx, words[0])
	case isUsual:
		subject, ok := p.labels[owner]
		if !ok {
			subject = inWords(strings.TrimSuffix(owner, "Policy"))
		}
		return lang.Get(ctx, words[1], "subject", subject)
	case method == "authorize":
		return str.UpperFirst(inWords(owner))
	}

	return str.UpperFirst(inWords(method))
}

func inWords(name string) string {
	return strings.ReplaceAll(str.Snake(name), "_", " ")
}
