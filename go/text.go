package permissions

import (
	_ "embed"

	"halogenhq.dev/halogen/i18n"
)

// text is a key of what the plugin says, in lang/en.json, which the crate's
// catalog matches key for key.
type text string

const (
	textRole                  text = "role"
	textRoles                 text = "roles"
	textNavigation            text = "navigation"
	textColumnName            text = "columns.name"
	textColumnAbilities       text = "columns.abilities"
	textColumnUsers           text = "columns.users"
	textColumnGlobal          text = "columns.global"
	textFormName              text = "form.name"
	textFormAbilities         text = "form.abilities"
	textNoLongerChecked       text = "form.no_longer_checked"
	textAbilityViewAny        text = "abilities.view_any"
	textAbilityView           text = "abilities.view"
	textAbilityCreate         text = "abilities.create"
	textAbilityUpdate         text = "abilities.update"
	textAbilityDelete         text = "abilities.delete"
	textAbilityRestore        text = "abilities.restore"
	textAbilityForceDelete    text = "abilities.force_delete"
	textAbilityExport         text = "abilities.export"
	textAbilityImport         text = "abilities.import"
	textAbilityReorder        text = "abilities.reorder"
	textAbilityShareViews     text = "abilities.share_views"
	textAbilityAuthorizeSave  text = "abilities.authorize_submit"
	textAssignLabel           text = "assign.label"
	textAssignHeading         text = "assign.heading"
	textAssignDescription     text = "assign.description"
	textAssignRoles           text = "assign.roles"
	textAssignGive            text = "assign.give"
	textAssignTake            text = "assign.take"
	textAssignSaved           text = "assign.saved"
	textUsersColumn           text = "users.column"
	textUsersFilter           text = "users.filter"
	textChangesRoles          text = "changes.roles"
	textChangesAbilities      text = "changes.abilities"
	textLacksAbility          text = "denied.lacks_ability"
	textLacksRole             text = "denied.lacks_role"
	textSuperAdminOnly        text = "denied.super_admin"
	textRenameSuperAdmin      text = "denied.rename_super_admin"
	textDeleteSuperAdmin      text = "denied.delete_super_admin"
	textLastSuperAdmin        text = "denied.last_super_admin"
	textGlobalRole            text = "denied.global_role"
	textNameTaken             text = "denied.name_taken"
	textUnknownRole           text = "denied.unknown_role"
)

//go:embed lang/en.json
var english []byte

// Catalog is what the plugin says, which an application translates with
// halogen.Panel.CatalogTranslations, key for key of lang/en.json.
var Catalog = i18n.NewCatalog("permissions",
	textRole, textRoles, textNavigation, textColumnName, textColumnAbilities, textColumnUsers, textColumnGlobal,
	textFormName, textFormAbilities, textNoLongerChecked,
	textAbilityViewAny, textAbilityView, textAbilityCreate, textAbilityUpdate, textAbilityDelete, textAbilityRestore,
	textAbilityForceDelete, textAbilityExport, textAbilityImport, textAbilityReorder, textAbilityShareViews,
	textAbilityAuthorizeSave, textAssignLabel, textAssignHeading, textAssignDescription, textAssignRoles,
	textAssignGive, textAssignTake, textAssignSaved, textUsersColumn, textUsersFilter, textChangesRoles,
	textChangesAbilities, textLacksAbility, textLacksRole, textSuperAdminOnly, textRenameSuperAdmin,
	textDeleteSuperAdmin, textLastSuperAdmin, textGlobalRole, textNameTaken, textUnknownRole,
).Messages("en", english)
