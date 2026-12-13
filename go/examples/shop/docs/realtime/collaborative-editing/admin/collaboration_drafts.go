// Package admin holds the product descriptions that admins write together,
// of the Go edition's page "Write rich text together"
// (docs/go/realtime/collaborative-editing.md).
package admin

//#region realtime/collaborative-editing/1
import "halogenhq.dev/halogen/collaboration"

// CollaborationDrafts keeps the shared drafts of the panel's collaborative
// fields in the halogen_collaboration_drafts table, one for each field of a
// record.
var CollaborationDrafts = collaboration.New("halogen_collaboration_drafts")

//#endregion realtime/collaborative-editing/1
