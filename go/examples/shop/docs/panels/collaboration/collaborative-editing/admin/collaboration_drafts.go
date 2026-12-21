// Package admin holds the product descriptions that admins write together for
// docs/panels/collaboration.md.
package admin

//#region panels/collaboration/1
import "halogenhq.dev/halogen/collaboration"

// CollaborationDrafts keeps the shared drafts of the panel's collaborative
// fields in the halogen_collaboration_drafts table, one for each field of a
// record.
var CollaborationDrafts = collaboration.New("halogen_collaboration_drafts")

//#endregion panels/collaboration/1
