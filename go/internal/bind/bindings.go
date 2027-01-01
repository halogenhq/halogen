package bind

import (
	"context"
	"encoding/json/jsontext"
	"iter"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/schema"
)

// A builder embeds the binding of its kind under an unexported alias and
// sets it as it is built, so that the panel calls the method that the
// binding promotes, which no host's documentation shows. An interface that
// the panel takes embeds the binder of the kind the same way, so that only
// Halogen's builders satisfy it.

// Placed returns bind, whose problems name the call of the constructor that
// sets it.
func Placed[A, R any](bind func(over A) (R, error)) func(over A) (R, error) {
	site := callsite.Here()

	return func(over A) (R, error) {
		bound, err := bind(over)

		return bound, site.At(err)
	}
}

// PlacedWith returns bind, which takes a second argument, as [Placed] does.
func PlacedWith[A, B, R any](bind func(over A, with B) (R, error)) func(over A, with B) (R, error) {
	site := callsite.Here()

	return func(over A, with B) (R, error) {
		bound, err := bind(over, with)

		return bound, site.At(err)
	}
}

// PlacedAction returns bind, whose action says where the host declares it, as
// its problems do.
func PlacedAction(bind ActionBinding) ActionBinding {
	site := callsite.Here()

	return func(target ActionTarget) (ActionItem, error) {
		item, err := bind(target)
		if item.Action != nil {
			item.Action.Site = site
		}

		return item, site.At(err)
	}
}

// ActionBinder is an action that a place lists: a table's, a page's, a
// field's or an action group's.
type ActionBinder interface {
	BindAction(target ActionTarget) (ActionItem, error)
}

// ActionBinding is a builder's ActionBinder.
type ActionBinding func(target ActionTarget) (ActionItem, error)

// BindAction binds the action over target.
func (b ActionBinding) BindAction(target ActionTarget) (ActionItem, error) { return b(target) }

// FormActionBinder is an action that a form shows beside its fields, which
// runs on the form's state S with the form's run.
type FormActionBinder[S any] interface {
	BindFormAction(probe *Probe, run StateRun[S]) (FormAction, error)
}

// FormActionBinding is a builder's FormActionBinder.
type FormActionBinding[S any] func(probe *Probe, run StateRun[S]) (FormAction, error)

// BindFormAction binds the action over the form's probe.
func (b FormActionBinding[S]) BindFormAction(probe *Probe, run StateRun[S]) (FormAction, error) {
	return b(probe, run)
}

// StateRun runs hook on the state S of a form as held, over probe, the
// form's model, and returns what the hook changed.
type StateRun[S any] func(ctx context.Context, probe *Probe, held FormState, hook func(ctx context.Context, state S) error) (schema.FormStatePatch, error)

// FormState is a form as the browser holds it.
type FormState struct {
	Operation schema.Operation
	// Values are the fields' values, by column.
	Values map[string]jsontext.Value
	// Lists are the repeaters that the user sees, by column.
	Lists map[string]StateList
}

// StateList is a repeater of a form that the browser holds.
type StateList struct {
	// Start is what an added item starts with.
	Start map[string]jsontext.Value
	// IsLocked is whether the user may not change it.
	IsLocked bool
	// MaxItems is the most items that it takes, or nil for any.
	MaxItems *int
	// Lists are the repeaters of an item, by column.
	Lists map[string]StateList
}

// HeaderActionBinder is a record action in a form section's header.
type HeaderActionBinder interface {
	BindHeaderAction(probe *Probe) (HeaderAction, error)
}

// PanelActionBinder is an action of the panel, which runs for the
// logged-in user on no record.
type PanelActionBinder interface {
	BindPanelAction(target ActionTarget) (*Action, error)
}

// PanelActionBinding is a builder's PanelActionBinder.
type PanelActionBinding func(target ActionTarget) (*Action, error)

// BindPanelAction binds the action for the users of target.
func (b PanelActionBinding) BindPanelAction(target ActionTarget) (*Action, error) { return b(target) }

// EntryBinding is what a form component that an entry embeds holds: the
// entry's own bind, which Binds sets as the entry is built.
type EntryBinding struct {
	bind func(probe *Probe, place EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error)
}

// Binds sets how the entry binds where its place says: it records itself
// on the probe with AddEntry, and props, when set, returns the props that it
// takes for each request, such as its label in the request's locale.
func (b *EntryBinding) Binds(bind func(probe *Probe, place EntryPlace) (component schema.Component, props func(ctx context.Context) (map[string]any, error), err error)) {
	site := callsite.Here()
	b.bind = func(probe *Probe, place EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
		component, props, err := bind(probe, place)

		return component, props, site.At(err)
	}
}

// BindEntry binds the entry over probe where place says.
func (b EntryBinding) BindEntry(probe *Probe, place EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	return b.bind(probe, place)
}

// InfolistBinder is an infolist, which binds over its model's probe.
type InfolistBinder interface {
	BindInfolist(probe *Probe) (Infolist, error)
}

// InfolistBinding is a builder's InfolistBinder.
type InfolistBinding func(probe *Probe) (Infolist, error)

// BindInfolist binds the infolist over probe.
func (b InfolistBinding) BindInfolist(probe *Probe) (Infolist, error) { return b(probe) }

// PeekBinder is the choice of a peek's entries, which binds over the probe of
// the related model.
type PeekBinder interface {
	BindPeek(probe *Probe) ([]string, error)
}

// PeekBinding is a builder's PeekBinder, which returns the entries' names.
type PeekBinding func(probe *Probe) ([]string, error)

// BindPeek binds the choice over probe.
func (b PeekBinding) BindPeek(probe *Probe) ([]string, error) { return b(probe) }

// InfolistLayoutBinding binds a form's components as an infolist's, laid
// out in columns, which what names in a problem.
type InfolistLayoutBinding func(probe *Probe, what string, columns schema.Responsive[int]) (Infolist, error)

// BindInfolistLayout binds the components over probe.
func (b InfolistLayoutBinding) BindInfolistLayout(probe *Probe, what string, columns schema.Responsive[int]) (Infolist, error) {
	return b(probe, what, columns)
}

// FormBinder is a form, which binds over its model's probe.
type FormBinder interface {
	BindForm(probe *Probe) (Form, error)
}

// FormBinding is a builder's FormBinder.
type FormBinding func(probe *Probe) (Form, error)

// BindForm binds the form over probe.
func (b FormBinding) BindForm(probe *Probe) (Form, error) { return b(probe) }

// TableBinder is a table, which binds over its model's probe with the
// column of its records' titles.
type TableBinder interface {
	BindTable(probe *Probe, title string) (Table, error)
}

// TableBinding is a builder's TableBinder.
type TableBinding func(probe *Probe, title string) (Table, error)

// BindTable binds the table over probe.
func (b TableBinding) BindTable(probe *Probe, title string) (Table, error) { return b(probe, title) }

// WidgetBinding is a builder's WidgetItem.
type WidgetBinding func(target WidgetTarget) (Widget, error)

// BindWidget binds the widget to its place.
func (b WidgetBinding) BindWidget(target WidgetTarget) (Widget, error) { return b(target) }

// ExportBinder is an export's columns, which bind over the model's probe.
type ExportBinder interface {
	BindExport(probe *Probe) (Exporter, error)
}

// ExportBinding is a builder's ExportBinder.
type ExportBinding func(probe *Probe) (Exporter, error)

// BindExport binds the export over probe.
func (b ExportBinding) BindExport(probe *Probe) (Exporter, error) { return b(probe) }

// ImportBinder is an import's columns, which bind over the model's probe.
type ImportBinder interface {
	BindImport(probe *Probe) (Importer, error)
}

// ImportBinding is a builder's ImportBinder.
type ImportBinding func(probe *Probe) (Importer, error)

// BindImport binds the import over probe.
func (b ImportBinding) BindImport(probe *Probe) (Importer, error) { return b(probe) }

// AIAccessBinder is what a resource opens to AI.
type AIAccessBinder interface {
	BindAIAccess(probe *Probe) (Exposure, error)
}

// AIAccessBinding is a builder's AIAccessBinder.
type AIAccessBinding func(probe *Probe) (Exposure, error)

// BindAIAccess binds the access over the resource's probe.
func (b AIAccessBinding) BindAIAccess(probe *Probe) (Exposure, error) { return b(probe) }

// APIAccessBinder is what a resource opens to the HTTP API.
type APIAccessBinder interface {
	BindAPIAccess(probe *Probe) (Exposure, error)
}

// APIAccessBinding is a builder's APIAccessBinder.
type APIAccessBinding func(probe *Probe) (Exposure, error)

// BindAPIAccess binds the access over the resource's probe.
func (b APIAccessBinding) BindAPIAccess(probe *Probe) (Exposure, error) { return b(probe) }

// APIBinder is the settings of a panel's HTTP API.
type APIBinder interface {
	BindAPI() API
}

// APIBinding is a builder's APIBinder.
type APIBinding func() API

// BindAPI returns the settings.
func (b APIBinding) BindAPI() API { return b() }

// MCPBinder is the settings of a panel's MCP server.
type MCPBinder interface {
	BindMCP() MCP
}

// MCPBinding is a builder's MCPBinder.
type MCPBinding func() MCP

// BindMCP returns the settings.
func (b MCPBinding) BindMCP() MCP { return b() }

// AssistantBinder is the settings of a panel's assistant.
type AssistantBinder interface {
	BindAssistant() Assistant
}

// AssistantBinding is a builder's AssistantBinder.
type AssistantBinding func() Assistant

// BindAssistant returns the settings.
func (b AssistantBinding) BindAssistant() Assistant { return b() }

// ResourceItemBinder is a resource of a panel, as a navigation item names it.
type ResourceItemBinder interface {
	BindResourceItem() NavigationTarget
}

// ResourceItemBinding is a resource's ResourceItemBinder.
type ResourceItemBinding struct{ member any }

// ResourceItemOf returns the binding of the resource whose panel's value is
// member.
func ResourceItemOf(member any) ResourceItemBinding { return ResourceItemBinding{member} }

// BindResourceItem returns the resource as a navigation item names it.
func (b ResourceItemBinding) BindResourceItem() NavigationTarget {
	return NavigationTarget{Member: b.member}
}

// PageItemBinder is a page of a panel, as a navigation item names it.
type PageItemBinder interface {
	BindPageItem() NavigationTarget
}

// PageItemBinding is a page's PageItemBinder.
type PageItemBinding struct{ member any }

// PageItemOf returns the binding of the page whose panel's value is member.
func PageItemOf(member any) PageItemBinding { return PageItemBinding{member} }

// BindPageItem returns the page as a navigation item names it.
func (b PageItemBinding) BindPageItem() NavigationTarget { return NavigationTarget{Member: b.member} }

// ClusterItemBinder is a cluster of a panel, as a navigation item names it.
type ClusterItemBinder interface {
	BindClusterItem() NavigationTarget
}

// ClusterItemBinding is a cluster's ClusterItemBinder.
type ClusterItemBinding struct{ member any }

// ClusterItemOf returns the binding of the cluster whose panel's value is
// member.
func ClusterItemOf(member any) ClusterItemBinding { return ClusterItemBinding{member} }

// BindClusterItem returns the cluster as a navigation item names it.
func (b ClusterItemBinding) BindClusterItem() NavigationTarget {
	return NavigationTarget{Member: b.member}
}

// ParentItemBinder is a resource or a page of a panel, as a navigation item
// names the item that it nests under.
type ParentItemBinder interface {
	BindParentItem() NavigationTarget
}

// ParentItemBinding is a resource's or a page's ParentItemBinder.
type ParentItemBinding struct{ member any }

// ParentItemOf returns the binding of the resource or the page whose panel's
// value is member.
func ParentItemOf(member any) ParentItemBinding { return ParentItemBinding{member} }

// BindParentItem returns the resource or the page as a navigation item's
// parent names it.
func (b ParentItemBinding) BindParentItem() NavigationTarget {
	return NavigationTarget{Member: b.member}
}

// NavigationItemBinding is the item that a navigation.Item holds.
type NavigationItemBinding struct{ item *NavigationItem }

// NavigationItemOf returns the binding of item.
func NavigationItemOf(item *NavigationItem) NavigationItemBinding { return NavigationItemBinding{item} }

// BindItem returns the item as the panel reads it.
func (b NavigationItemBinding) BindItem() *NavigationItem { return b.item }

// GroupedItem is an item of a navigation that a host builds, with the label
// of its group, whose key is empty for none.
type GroupedItem struct {
	Group i18n.Label
	Item  *NavigationItem
}

// NavigationItemsBinding is the groups and the items that a
// navigation.Builder adds.
type NavigationItemsBinding struct {
	groups *[]*NavigationGroup
	items  *[]GroupedItem
}

// NavigationItemsOf returns the binding of groups and items.
func NavigationItemsOf(groups *[]*NavigationGroup, items *[]GroupedItem) NavigationItemsBinding {
	return NavigationItemsBinding{groups, items}
}

// BindGroups returns the groups, in their order.
func (b NavigationItemsBinding) BindGroups() []*NavigationGroup { return *b.groups }

// BindItems returns each item with the label of its group, in the order that
// the builder adds them.
func (b NavigationItemsBinding) BindItems() iter.Seq2[i18n.Label, *NavigationItem] {
	return func(yield func(i18n.Label, *NavigationItem) bool) {
		for _, entry := range *b.items {
			if !yield(entry.Group, entry.Item) {
				return
			}
		}
	}
}

// MenuItemBinding is the item that a navigation.MenuItem holds.
type MenuItemBinding struct{ item *MenuItem }

// MenuItemOf returns the binding of item.
func MenuItemOf(item *MenuItem) MenuItemBinding { return MenuItemBinding{item} }

// BindMenuItem returns the item as the panel reads it.
func (b MenuItemBinding) BindMenuItem() *MenuItem { return b.item }
