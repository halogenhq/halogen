package admin

import "halogenhq.dev/halogen/ai"

// AccessTokens keeps the personal access tokens that the team creates on
// their profile, with which their AI clients and scripts call the panel as
// them.
var AccessTokens = ai.NewAccessTokens("halogen_access_tokens")
