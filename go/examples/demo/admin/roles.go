package admin

import (
	permissions "github.com/halogenhq/halogen-permissions/go"

	"demo/models"
)

// SuperAdmin is the role of the editor-in-chief, who passes every check.
const SuperAdmin = "Editor-in-chief"

// staffRoles is the Roles page at the Administration desk, beside the staff.
func staffRoles() *permissions.Plugin[models.User] {
	return permissions.New[models.User]().SuperAdmin(SuperAdmin).NavigationGroup(deskAdministration)
}
