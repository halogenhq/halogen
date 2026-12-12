package collaboration_test

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/collaboration"
)

var _ halogen.CollaborationDraftStore = collaboration.New("halogen_collaboration_drafts")
