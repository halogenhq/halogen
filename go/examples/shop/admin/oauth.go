package admin

//#region integrations/oauth/2
import "halogenhq.dev/halogen/ai"

// OAuth keeps the AI clients that the team connected, with what each member
// let theirs do, in the tables whose names start with halogen_oauth.
var OAuth = ai.NewOAuthServer("halogen_oauth")

//#endregion integrations/oauth/2
