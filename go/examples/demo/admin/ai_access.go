package admin

import "halogenhq.dev/halogen/ai"

// AccessTokens keeps the personal access tokens that the staff create on
// their profile, with which their AI clients, such as Claude Code, work in
// the newsroom as them: read-only, or narrowed to a few resources, for 90
// days at most. An admin revokes a colleague's from their Staff page, and
// the schedule's halogen:prune clears the expired ones. The contributors'
// portal keeps its writers' tokens in the same table, and each panel accepts
// its own alone.
var AccessTokens = ai.NewAccessTokens("halogen_access_tokens")

// OAuth keeps the clients that the staff connected to the newsroom's MCP
// server and its API, such as Claude and ChatGPT, with what they allowed each
// on the consent page for each of the two. A client that predates metadata
// documents registers itself.
var OAuth = ai.NewOAuthServer("halogen_oauth").DynamicClientRegistration()
