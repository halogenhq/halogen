// Package halogentest tests a panel: its lists, forms, actions, pages, events and stores, in a
// feature test of the application or of a plugin. Each helper checks what it reads against the
// contract that go/schema embeds, as the Rust test kit's do. What tests Halogen itself is in
// package conformance.
//
// # The development server
//
// [NewDevMCP] calls the tools of halogen:mcp without its transport or its build tag. [DevMCP.Call]
// returns a tool's answer, checked against what the tool says of it and against the contract, or the
// error that it tells the agent.
//
// # Lists
//
// [ReadList] reads a resource's list page, a full visit or a partial reload of its table, checks
// its props against the contract and returns a [ListPage]. [ReadRelationManager] reads a relation
// manager's table from its record's page and returns a [RelationManagerTable]. Both carry the same
// chained assertions, with Filament's names: the records that the table shows by route key
// (AssertCanSeeTableRecords, AssertCanNotSeeTableRecords), how many it matches
// (AssertCountTableRecords), its columns and filters by name (AssertTableColumnExists,
// AssertTableFilterExists), the abilities that it grants each record (AssertRecordAllowed,
// AssertRecordForbidden), each row's editable cells (AssertCellEnabled, AssertCellDisabled,
// AssertCellLabel) and actions (AssertRecordActionVisible and its Hidden, Enabled, Disabled and
// HasURL forms), the toolbar's actions (AssertBulkActionVisible, AssertBulkActionHidden,
// AssertBulkActionAllowed, AssertBulkActionNotAllowed) and the header's
// (AssertHeaderActionVisible, AssertHeaderActionHidden), and an action's label
// (AssertActionHasLabel). A record's key is any value that names it, an id or a slug, which the
// assertions compare as the page writes route keys.
//
// [NewRelationManager] names a relation manager by its record's page and its relation, and sends
// the requests that its tab, its modals and its actions send: [RelationManager.Page] and
// [RelationManager.Reload] read its table, [RelationManager.Store], [RelationManager.Update] and
// [RelationManager.Link] write, and [RelationManager.Linkable] lists what a link action offers.
//
// # Pages
//
// [AssertRecordActionVisible], [AssertRecordActionHidden], [AssertRecordActionEnabled],
// [AssertRecordActionDisabled] and [AssertRecordActionHasURL] read the actions that an edit or
// View page's header shows on its record. [AssertHeaderActionVisible], [AssertHeaderActionHidden]
// and [AssertActionHasLabel] read the header's actions of a list, an edit page or a View page.
// [AssertPageActionVisible], [AssertPageActionHidden], [AssertPageActionEnabled] and
// [AssertPageActionDisabled] read the header's actions of a schema page, a custom page or a
// dashboard. [AssertNotified], [AssertNotification], [AssertNotNotified] and [AssertActionHalted]
// read the toasts that the page that followed a write or an action's run shows.
//
// # Events
//
// A panel dispatches a write event for each record that it creates, saves or deletes, and a
// security event for each login, failed login, lockout and logout. [AssertWriteEvent] and
// [AssertSecurityEvent] assert them on Laravel's event fake, [eventtest.New], with a function
// that the event must match.
//
// # The contract
//
// [Validate] checks JSON against a definition of the contract, such as
// "pages.schema.json#/$defs/ResourcesIndexProps", with santhosh-tekuri/jsonschema, offline: the
// contract's files are registered under [schema.ContractBase], and no reference is fetched.
package halogentest
