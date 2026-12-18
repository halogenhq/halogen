package admin

import "halogenhq.dev/halogen/assistant"

// Screens keeps the screens that the assistant composed and the team saved,
// in the halogen_screens table, as their queries.
var Screens = assistant.NewScreens("halogen_screens")
