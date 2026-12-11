package halogen

import (
	"errors"
	"strings"
	"unicode"
	"unicode/utf8"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

// The Inertia pages of a resource, by the names that the contract's pages
// give them.
const (
	pageIndex  = "Halogen/Resources/Index"
	pageCreate = "Halogen/Resources/Create"
	pageEdit   = "Halogen/Resources/Edit"
)

// resourcePages answers a resource's routes in a panel.
type resourcePages[U auth.Authenticatable] struct {
	panel    *Panel[U]
	resource AnyResource
}

// index answers the resource's list: the page of records that the query
// string asks for.
func (pg *resourcePages[U]) index(r *web.Request) *web.Response {
	resource := pg.resource
	if err := resource.AuthorizeViewAny(r); err != nil {
		return web.Fail(err)
	}
	query := resource.Query(r)
	listing, err := resource.Index(r, query)
	if err != nil {
		return web.Fail(err)
	}
	can := schema.RecordAbilities{}
	for _, row := range listing.Rows {
		key, err := resource.RouteKey(row)
		if err != nil {
			return web.Fail(err)
		}
		abilities, err := pg.abilities(r, row)
		if err != nil {
			return web.Fail(err)
		}
		can[key] = abilities
	}
	canCreate, err := pg.canCreate(r)
	if err != nil {
		return web.Fail(err)
	}

	return inertia.Render(pageIndex, inertia.Props{
		"resource":      resource.Declared(),
		"records":       listing.Records,
		"query":         query,
		"can":           can,
		"canCreate":     canCreate,
		"actionStates":  map[string]schema.RecordActionState{},
		"headerActions": []schema.ActionItem{},
		"headerWidgets": []schema.Widget{},
		"footerWidgets": []schema.Widget{},
	})
}

// create answers the resource's create page.
func (pg *resourcePages[U]) create(r *web.Request) *web.Response {
	if _, err := pg.writes(r, nil, ""); err != nil {
		return web.Fail(err)
	}

	return inertia.Render(pageCreate, inertia.Props{
		"resource":      pg.resource.Declared(),
		"actionStates":  map[string]schema.RecordActionState{},
		"formActions":   map[string]schema.RecordActionState{},
		"headerActions": []schema.ActionItem{},
		"optionLabels":  schema.OptionLabels{},
	})
}

// store creates a record from the create page's form, and goes to its edit
// page with a toast that says so.
func (pg *resourcePages[U]) store(r *web.Request) *web.Response {
	writes, err := pg.writes(r, nil, "")
	if err != nil {
		return web.Fail(err)
	}
	record, err := writes.Store(r)
	if err != nil {
		return web.Fail(err)
	}
	pg.saved(r, "resources.notifications.created")

	return pg.redirectToEdit(record)
}

// edit answers a record's edit page.
func (pg *resourcePages[U]) edit(r *web.Request) *web.Response {
	record, err := pg.resource.Find(r, "record")
	if err != nil {
		return web.Fail(err)
	}
	if _, err := pg.writes(r, record, schema.RecordAbilityUpdate); err != nil {
		return web.Fail(err)
	}
	attributes, err := pg.resource.Attributes(record)
	if err != nil {
		return web.Fail(err)
	}
	headerActions := []schema.ActionItem{}
	canDelete, err := isAllowed(pg.resource.Authorize(r, schema.RecordAbilityDelete, record))
	if err != nil {
		return web.Fail(err)
	}
	if canDelete {
		headerActions = append(headerActions, schema.ActionItem{Action: pg.deleteAction()})
	}

	return inertia.Render(pageEdit, inertia.Props{
		"resource":         pg.resource.Declared(),
		"record":           attributes,
		"canView":          false,
		"actionStates":     map[string]schema.RecordActionState{},
		"formActions":      map[string]schema.RecordActionState{},
		"headerActions":    headerActions,
		"headerWidgets":    []schema.Widget{},
		"footerWidgets":    []schema.Widget{},
		"entryUrls":        map[string]string{},
		"fileUrls":         schema.FileURLs{},
		"optionLabels":     schema.OptionLabels{},
		"relationManagers": []schema.RelationManagerTab{},
	})
}

// update writes the edit page's form to its record, and goes back to the
// record's edit page, at its route key as the save leaves it, with a toast
// that says so.
func (pg *resourcePages[U]) update(r *web.Request) *web.Response {
	record, err := pg.resource.Find(r, "record")
	if err != nil {
		return web.Fail(err)
	}
	writes, err := pg.writes(r, record, schema.RecordAbilityUpdate)
	if err != nil {
		return web.Fail(err)
	}
	if err := writes.Update(r, record); err != nil {
		return web.Fail(err)
	}
	pg.saved(r, "resources.notifications.saved")

	return pg.redirectToEdit(record)
}

// action runs a record's action: delete, the one action that the spike's
// resources have, which goes to the list.
func (pg *resourcePages[U]) action(r *web.Request) *web.Response {
	if r.PathValue("action") != "delete" {
		return web.Fail(auth.DenyAsNotFound())
	}
	record, err := pg.resource.Find(r, "record")
	if err != nil {
		return web.Fail(err)
	}
	writes, err := pg.writes(r, record, schema.RecordAbilityDelete)
	if err != nil {
		return web.Fail(err)
	}
	if err := writes.Delete(r, record); err != nil {
		return web.Fail(err)
	}
	NewNotification(pg.panel.trans("resources.deleted", nil)).Send(r)

	return web.RedirectRoute(pg.panel.routeName(pg.resource.Labels().Slug, "index"))
}

// writes returns the resource's writes when the user may do ability with
// record, or create a record when record is nil: a 404 for a resource that
// writes nothing, and the policy's own denial, its status and message kept,
// for a user whom it denies.
func (pg *resourcePages[U]) writes(r *web.Request, record any, ability schema.RecordAbility) (ResourceWrites, error) {
	writes, ok := pg.resource.(ResourceWrites)
	if !ok {
		return nil, auth.DenyAsNotFound()
	}
	if record == nil {
		return writes, pg.resource.AuthorizeCreate(r)
	}

	return writes, pg.resource.Authorize(r, ability, record)
}

// canCreate reports whether the user may create a record of a resource that
// writes.
func (pg *resourcePages[U]) canCreate(r *web.Request) (bool, error) {
	if _, ok := pg.resource.(ResourceWrites); !ok {
		return false, nil
	}

	return isAllowed(pg.resource.AuthorizeCreate(r))
}

// abilities returns what the user may do with record in the list: update and
// delete it, for a resource that writes.
func (pg *resourcePages[U]) abilities(r *web.Request, record any) ([]schema.RecordAbility, error) {
	abilities := []schema.RecordAbility{}
	if _, ok := pg.resource.(ResourceWrites); !ok {
		return abilities, nil
	}
	for _, ability := range []schema.RecordAbility{schema.RecordAbilityUpdate, schema.RecordAbilityDelete} {
		allowed, err := isAllowed(pg.resource.Authorize(r, ability, record))
		if err != nil {
			return nil, err
		}
		if allowed {
			abilities = append(abilities, ability)
		}
	}

	return abilities, nil
}

// deleteAction returns the edit page's delete action, which asks the user
// to confirm.
func (pg *resourcePages[U]) deleteAction() *schema.Action {
	return &schema.Action{
		Name:                 "delete",
		Label:                pg.panel.trans("actions.delete", nil),
		Icon:                 "trash",
		Color:                schema.ColorDanger,
		RequiresConfirmation: true,
		ModalWidth:           schema.WidthMD,
	}
}

// saved sends the toast of a save, message with the resource's model label.
func (pg *resourcePages[U]) saved(r *web.Request, message string) {
	label := pg.resource.Labels().ModelLabel
	NewNotification(upperFirst(pg.panel.trans(message, map[string]string{"label": label}))).Send(r)
}

// redirectToEdit goes to record's edit page.
func (pg *resourcePages[U]) redirectToEdit(record any) *web.Response {
	key, err := pg.resource.RouteKey(record)
	if err != nil {
		return web.Fail(err)
	}

	return web.RedirectRoute(pg.panel.routeName(pg.resource.Labels().Slug, "edit"), "record", key)
}

// isAllowed reports whether an authorization check allows, for what a page
// shows: a denial is false, and any other error the check's failure.
func isAllowed(err error) (bool, error) {
	var denial *auth.Denial
	if errors.As(err, &denial) {
		return false, nil
	}

	return err == nil, err
}

// trans returns the message of key in the panel's catalog, with each
// :name placeholder replaced by its value in replace.
func (p *Panel[U]) trans(key string, replace map[string]string) string {
	message, ok := p.translations[key]
	if !ok {
		return key
	}
	for name, value := range replace {
		message = strings.ReplaceAll(message, ":"+name, value)
	}

	return message
}

// upperFirst returns text with its first letter in upper case, as a toast's
// title starts.
func upperFirst(text string) string {
	first, size := utf8.DecodeRuneInString(text)

	return string(unicode.ToUpper(first)) + text[size:]
}
