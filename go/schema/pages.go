package schema

import "encoding/json/jsontext"

// AccessTokenItem is a personal access token as the account page lists it, without its plain text
// or its hash.
type AccessTokenItem struct {
	// CreatedAt is when it was created, as an RFC 3339 instant.
	CreatedAt string `json:"createdAt"`
	// ExpiresAt is when it stops working.
	ExpiresAt string `json:"expiresAt"`
	// Grant is what the token lets a client do.
	Grant AIGrantSummary `json:"grant"`
	// ID is the token's ID, which Revoke names.
	ID string `json:"id"`
	// IsExpired is whether it stopped working already.
	IsExpired bool `json:"isExpired"`
	// LastUsedAt is when it last authenticated a request, to the minute.
	LastUsedAt *string `json:"lastUsedAt,omitzero"`
	// Name is the name its user gave it, such as the client it's for.
	Name string `json:"name"`
}

// AccountDeletionState is the profile's section that deletes the user's account, which a recent
// confirmation of the user's password or second factor comes before.
type AccountDeletionState struct {
	// Denial is why the user may not delete their account, which the section shows in place of its
	// button: the policy's reason, or that the user acts as another. Absent when they may.
	Denial *string `json:"denial,omitzero"`
	// URL is the profile's own URL, where a `DELETE` deletes the account, then logs the user out and
	// leads to the login page.
	URL string `json:"url"`
}

// ActivityChange is a field that an entry changed, as the viewer may see it now, what a relation
// manager attached and detached, or what an action reported that it changed beyond the record's
// columns.
type ActivityChange struct {
	// Component is the form's field, which formats both values as the record's View page would.
	Component *Component `json:"component,omitzero"`
	// Field is the field's name, the relation manager's prop, as `relationManager:tags`, whose values
	// are the keys that it attached in `new` and those that it detached in `old`, or the name of what
	// an action reported.
	Field string `json:"field"`
	// ItemKeys is what the items of a list of related records hold their record's key under, by the
	// list's path, as `slots.cues`. Two items with one key are the same item before and after the
	// write. A related record that the write left as it was may hold its key alone. A list that a
	// column holds has no entry here.
	ItemKeys map[string]string `json:"itemKeys,omitzero"`
	// Label is the field's label, the relation manager's title, or the label that the action gave
	// what it reported.
	Label string `json:"label"`
	// Masked is whether the value is secret: the activity log shows that it changed alone, and a
	// proposal the value that it writes, with `old` null.
	Masked *bool `json:"masked,omitzero"`
	// New is the value after the write, `null` for a delete.
	New jsontext.Value `json:"new"`
	// Old is the value before the write, `null` for a create.
	Old jsontext.Value `json:"old"`
	// OptionLabels is the titles of the records that either value names, by the field or by the path
	// of a select in a list's items. A record whose title the viewer may not see has none, so its key
	// shows.
	OptionLabels OptionLabels `json:"optionLabels,omitzero"`
	// Restorable is whether Restore puts the field's old value back for the viewer: the resource is
	// Restorable, the viewer may write the field, and the log kept its old value, which it keeps of no
	// secret, relationship or file.
	Restorable *bool `json:"restorable,omitzero"`
}

// ActivityEntry is an entry of the activity log, as a viewer sees it.
type ActivityEntry struct {
	// Actor is the user who wrote, ran or did it, when the account still exists.
	Actor *PanelUser `json:"actor,omitzero"`
	// BatchSize is how many records the bulk run of the entry wrote, which share its batch.
	BatchSize *int64 `json:"batchSize,omitzero"`
	// Changes is the fields that the write changed and the viewer may see now, in the form's order,
	// then what an action reported that it changed beyond them.
	Changes []ActivityChange `json:"changes"`
	// CreatedAt is when it happened, in RFC 3339.
	CreatedAt string `json:"createdAt"`
	// Event is the event: `created`, `updated` or `deleted`, `values_restored` for a restore, an
	// action's wire name, `page_saved`, or a security event's, such as `logged_in`.
	Event string `json:"event"`
	// ID is the entry's ID, a ULID.
	ID string `json:"id"`
	// Kind is what the entry records.
	Kind ActivityKind `json:"kind"`
	// Label is what happened, in the panel's words: "Created", or an action's label.
	Label string `json:"label"`
	// Origin is where the entry comes from, when it isn't the actor on the panel's own pages: a
	// client, or a user, that acted as them.
	Origin *ActivityOrigin `json:"origin,omitzero"`
	// RecordKey is the record's key, when the entry has a record.
	RecordKey *string `json:"recordKey,omitzero"`
	// RecordURL is the record's View page, when the record still exists and the viewer may view it.
	RecordURL *string `json:"recordUrl,omitzero"`
	// Resource is the slug of the resource or of the page that the entry happened on, when it has
	// one: a record's resource, a saved page, or the resource or page whose action ran on no record.
	Resource *string `json:"resource,omitzero"`
	// RestoreURL is where Restore previews the entry's restorable changes, `GET` with `field` for one
	// of them, and puts their old values back, `POST` with an ActivityRestoreWrite: present when the
	// viewer may restore one of them.
	RestoreURL *string `json:"restoreUrl,omitzero"`
	// RestoredFrom is the entry whose old values this one put back, while the log keeps it.
	RestoredFrom *ActivityRestoredFrom `json:"restoredFrom,omitzero"`
}

// ActivityIndexProps is the props of the panel's activity log, `Halogen/Activity/Index`: its entries
// in a table, newest first, which filters them by actor, resource, event and
// date, leaves out the logins until a filter asks for them, searches them by the
// record's title or key, and expands each to its changes.
type ActivityIndexProps struct {
	SharedProps

	// Can is what the user may do to each entry, which is nothing.
	Can RecordAbilities `json:"can"`
	// Query is the table's search, sort, filters and page.
	Query TableQuery `json:"query"`
	// RecordIconNodes is the drawings of the icons that the fields of the entries' changes name.
	RecordIconNodes IconNodes `json:"recordIconNodes,omitzero"`
	// RecordURLs is where each entry's row leads: its record's View page, or nowhere.
	RecordURLs RecordURLs `json:"recordUrls"`
	// Records is the page of entries that the query asks for, each an `ActivityEntry` under `entry`
	// beside the columns' values.
	Records Records `json:"records"`
	// Resource is the log's table, as a resource whose slug is the page's path segment, `activity`.
	Resource Resource `json:"resource"`
}

// ActivityKind is what an entry of the activity log records.
type ActivityKind string

// The values of ActivityKind.
const (
	// A record was created.
	ActivityKindCreated ActivityKind = "created"
	// A record was updated, or the form of a page was saved.
	ActivityKindUpdated ActivityKind = "updated"
	// A record was deleted.
	ActivityKindDeleted ActivityKind = "deleted"
	// An action ran, on a record, or on none from a resource, a page or the panel.
	ActivityKindAction ActivityKind = "action"
	// A bulk action ran on a record, among the others of its run, which share its batch.
	ActivityKindBulkAction ActivityKind = "bulkAction"
	// A user logged in or out, reset their password, was denied a request, or exported or imported
	// records: an entry with an actor and no record.
	ActivityKindSecurity ActivityKind = "security"
)

// ActivityOrigin is where an entry of the activity log comes from, when it isn't the actor on the
// panel's own pages.
type ActivityOrigin struct {
	// Client is the client's name, such as `Claude`, for an MCP or an API client.
	Client *string `json:"client,omitzero"`
	// Conversation is the ID of the conversation in which the user approved the write, for the
	// assistant.
	Conversation *string `json:"conversation,omitzero"`
	// Impersonator is the name of the user who acted as the actor, when the account still exists, for
	// an impersonation.
	Impersonator *string `json:"impersonator,omitzero"`
	// Kind is what acted as the actor.
	Kind ActivityOriginKind `json:"kind"`
}

// ActivityOriginKind is what acted as the actor of an entry of the activity log.
type ActivityOriginKind string

// The values of ActivityOriginKind.
const (
	// An AI client, through the panel's MCP server.
	ActivityOriginKindMCP ActivityOriginKind = "mcp"
	// A client of the panel's HTTP API.
	ActivityOriginKindAPI ActivityOriginKind = "api"
	// The panel's assistant.
	ActivityOriginKindAssistant ActivityOriginKind = "assistant"
	// Another user, on the panel's own pages.
	ActivityOriginKindImpersonation ActivityOriginKind = "impersonation"
)

// ActivityPage is a page of a record's timeline, newest first: an infinite scroll prop, whose
// cursors travel apart from it.
type ActivityPage struct {
	// Data is the page's entries, newest first.
	Data []ActivityEntry `json:"data"`
	// IconNodes is the drawings of the icons that the changes' fields name. Absent without one.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
}

// ActivityRestorePreview is what Restore would write on the record as it stands, which `GET
// {restoreUrl}` answers as a write's preview tells it: each field whose value it changes, with its
// value now as `old` and the value it puts back as `new`, and the record's version, which the
// restore sends in `If-Match`.
type ActivityRestorePreview struct {
	// Changes is the fields that the restore changes, in the form's order: none when the record holds
	// their old values already.
	Changes []ActivityChange `json:"changes"`
	// IconNodes is the drawings of the icons that the changes' fields name. Absent without one.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// Version is the record's version as the preview read it: none for a resource that checks no
	// versions.
	Version *RecordVersion `json:"version,omitzero"`
}

// ActivityRestoreWrite is the JSON body of a restore, `POST {restoreUrl}`: the fields whose old
// values it puts back. `If-Match` holds the version that its preview read.
type ActivityRestoreWrite struct {
	// Fields is the fields, as the entry's changes name them, such as `title` or a locale's
	// `summary.vi`.
	Fields []string `json:"fields"`
}

// ActivityRestoredFrom is the entry whose old values a restore put back.
type ActivityRestoredFrom struct {
	// CreatedAt is when it happened, in RFC 3339.
	CreatedAt string `json:"createdAt"`
	// ID is the entry's ID, a ULID.
	ID string `json:"id"`
}

// AIAccessState is a user's AI access as one page shows it: their tokens and connected clients,
// with New token on their own profile, and Revoke wherever the page shows it.
type AIAccessState struct {
	// Clients is the AI clients that the user connected, newest first.
	Clients []AIClientItem `json:"clients"`
	// ClientsURL is the URL of the user's connected clients, whose Revoke deletes `{clientsUrl}/{id}`.
	// None in a panel without an OAuth server, whose page lists no clients.
	ClientsURL *string `json:"clientsUrl,omitzero"`
	// IsOwn is whether the page is the user's own, rather than a user's View page that an admin sees.
	IsOwn bool `json:"isOwn"`
	// MCPURL is the panel's MCP server, which a client connects to with a token. None in a panel that
	// serves its HTTP API alone.
	MCPURL *string `json:"mcpUrl,omitzero"`
	// NewToken is what New token offers: none where the page shows another user's access, or the panel
	// keeps no personal access tokens.
	NewToken *NewAccessTokenOptions `json:"newToken,omitzero"`
	// Tokens is the user's tokens that aren't revoked, newest first, the expired ones included.
	Tokens []AccessTokenItem `json:"tokens"`
	// TokensURL is the URL of the user's tokens: New token posts to it, and Revoke deletes
	// `{tokensUrl}/{id}`. None in a panel that keeps no personal access tokens, whose page lists no
	// tokens.
	TokensURL *string `json:"tokensUrl,omitzero"`
}

// AIClientItem is an AI client that the user connected through OAuth, or that their organization's
// identity provider granted access, with what it may do at each of the panel's servers. Revoke takes it
// from all of them.
type AIClientItem struct {
	// ConnectedAt is when the user, or the identity provider, first granted it access, as an RFC 3339
	// instant.
	ConnectedAt string `json:"connectedAt"`
	// Host is the host that the client's metadata names, such as `claude.ai`.
	Host *string `json:"host,omitzero"`
	// ID is the client's ID, which Revoke names.
	ID string `json:"id"`
	// LastUsedAt is when it last called the panel.
	LastUsedAt *string `json:"lastUsedAt,omitzero"`
	// LogoURL is the URL of the client's logo.
	LogoURL *string `json:"logoUrl,omitzero"`
	// Name is the client's name, from its metadata.
	Name string `json:"name"`
	// Servers is what the client may do at each server that it was let in, the MCP server before the
	// API.
	Servers []AIClientServer `json:"servers"`
}

// AIClientServer is what an AI client may do at one of the panel's servers: its MCP server or its
// HTTP API.
type AIClientServer struct {
	// Grant is what the client may do there.
	Grant AIGrantSummary `json:"grant"`
	// Issuer is the identity provider that granted the access, for a connection that the organization
	// manages, or none for the user's own consent.
	Issuer *string `json:"issuer,omitzero"`
	// Label is the server's name, such as `MCP server` or `HTTP API`.
	Label string `json:"label"`
}

// AIGrantSummary is what a credential's grant lets a client do, as a list shows it: its scopes, and
// the resources they cover.
type AIGrantSummary struct {
	// Resources is the labels of the resources that the scopes cover, or none for every resource of
	// the panel.
	Resources []string `json:"resources,omitzero"`
	// Scopes is the scopes, `read`, `write`, `delete` and `actions`, from the least to the most
	// privileged.
	Scopes []string `json:"scopes"`
	// Tenants is the names of the tenants that the credential works in, or none for wherever its user
	// works. A tenant that the user left is its key.
	Tenants []string `json:"tenants,omitzero"`
}

// AIResourceOption is a resource that a token may be narrowed to.
type AIResourceOption struct {
	// Label is the resource's label, such as `Posts`.
	Label string `json:"label"`
	// Value is the resource's slug, which the token's scopes name.
	Value string `json:"value"`
}

// AITenantOption is a tenant of the user's that a credential may be limited to.
type AITenantOption struct {
	// Label is the tenant's name, such as `The Forge`.
	Label string `json:"label"`
	// Value is the tenant's key, which the answer names.
	Value string `json:"value"`
}

// AppAuthenticationState is the user's app authentication.
type AppAuthenticationState struct {
	// CanRegenerateRecoveryCodes is whether the user may replace their recovery codes with new ones.
	CanRegenerateRecoveryCodes bool `json:"canRegenerateRecoveryCodes"`
	// CodeLength is how many digits the app's codes have.
	CodeLength int `json:"codeLength"`
	// IsEnabled is whether the user set an authenticator app up.
	IsEnabled bool `json:"isEnabled"`
	// IsRecoverable is whether the set-up gives recovery codes.
	IsRecoverable bool `json:"isRecoverable"`
	// RecoveryCodesRemaining is how many unused recovery codes the user has.
	RecoveryCodesRemaining int64 `json:"recoveryCodesRemaining"`
}

// AuthConfirmPasswordProps is the props of the confirm page, `Halogen/Auth/ConfirmPassword`, which
// an action that requires a password confirmation leads to: it asks for the user's password, or for
// their second factor when they turned one on.
type AuthConfirmPasswordProps struct {
	SharedProps
	PasswordConfirmation
}

// AuthLoginProps is the props of the login page, `Halogen/Auth/Login`.
type AuthLoginProps struct {
	SharedProps

	// Form is the login form: the panel's login page's, its login, password and "Remember me" unless
	// the page sets others. Absent with URL on a panel without a password login, which shows its other
	// buttons alone.
	Form *Form `json:"form,omitzero"`
	// HasExpired is whether the user's login reached the panel's limit on how long one lasts. Only
	// until the next login.
	HasExpired *bool `json:"hasExpired,omitzero"`
	// IdleTimeout is the panel's limit in seconds, which logged the user out because they weren't
	// active for as long. Only until the next login.
	IdleTimeout *int64 `json:"idleTimeout,omitzero"`
	// PasskeyLoginURL is where a passkey signs the user in, when the panel offers it: a `GET` answers
	// the WebAuthn request options as JSON, `{"publicKey": ..}`, and a `POST` takes the assertion as
	// `credential` with `remember`.
	PasskeyLoginURL Nullable[string] `json:"passkeyLoginUrl,omitzero"`
	// RegistrationURL is the sign-up page, when the panel has a registration.
	RegistrationURL Nullable[string] `json:"registrationUrl,omitzero"`
	// RequestPasswordResetURL is the page that asks for a link to reset a forgotten password, when the
	// panel has one.
	RequestPasswordResetURL Nullable[string] `json:"requestPasswordResetUrl,omitzero"`
	// SocialProviders is the buttons of the providers that the social login offers and the application
	// configured, in order.
	SocialProviders []SocialLoginProvider `json:"socialProviders,omitzero"`
	// URL is where the form posts. Absent without Form.
	URL *string `json:"url,omitzero"`
}

// AuthMultiFactorChallengeProps is the props of the second step of a login,
// `Halogen/Auth/MultiFactorChallenge`, which asks for a code or a passkey once the password passed,
// or of a session logged in elsewhere that hasn't met the challenge yet.
type AuthMultiFactorChallengeProps struct {
	SharedProps

	// HasRecovery is whether the user may answer with one of their recovery codes instead.
	HasRecovery bool `json:"hasRecovery"`
	// IsLoggedIn is whether the user is logged in already, as after a login elsewhere in the
	// application, so that the page offers to log out rather than to go back to the login page.
	IsLoggedIn bool `json:"isLoggedIn"`
	// LoginURL is the login page, which a user who isn't logged in yet may go back to.
	LoginURL string `json:"loginUrl"`
	// PasskeyOptions is the options of the passkey ceremony, which the browser passes to
	// `navigator.credentials.get`, when the provider is a passkey.
	PasskeyOptions jsontext.Value `json:"passkeyOptions,omitzero"`
	// Provider is the provider that the challenge asks for, by its ID.
	Provider string `json:"provider"`
	// Providers is the providers that the user turned on, in the panel's order, which the page offers
	// a choice between when there are several.
	Providers []MultiFactorChallengeProvider `json:"providers"`
	// ResendURL is where "Send a new code" posts, when the provider sends its codes, as email
	// authentication does.
	ResendURL Nullable[string] `json:"resendUrl,omitzero"`
	// URL is where the answer posts, as `{ provider, code }` or `{ recovery_code }`.
	URL string `json:"url"`
}

// AuthSetUpRequiredMultiFactorAuthenticationProps is the props of the page that a user whom the
// panel requires multi-factor authentication of sees until they turn a provider on,
// `Halogen/Auth/SetUpRequiredMultiFactorAuthentication`.
type AuthSetUpRequiredMultiFactorAuthenticationProps struct {
	SharedProps

	// ContinueURL is where "Continue" leads once a provider is on: the page that the user asked for,
	// or else the panel's home. None while the user has no provider on.
	ContinueURL Nullable[string] `json:"continueUrl,omitzero"`
	// MultiFactorAuthentication is each provider's state for the user, with its buttons, as the
	// profile shows them.
	MultiFactorAuthentication MultiFactorAuthenticationState `json:"multiFactorAuthentication"`
}

// ConsentResource is a resource that the consent page offers to narrow the scopes to.
type ConsentResource struct {
	// Label is the resource's plural label, such as `Posts`.
	Label string `json:"label"`
	// Slug is the resource's slug, which a narrowed scope names, as `posts` in `read:posts`.
	Slug string `json:"slug"`
}

// ConsentScope is a scope that a client asks for, as the consent page lists it.
type ConsentScope struct {
	// IsGranted is whether the user granted it to the client before, so that it stays granted.
	IsGranted bool `json:"isGranted"`
	// Label is what the scope lets the client do, in the user's language.
	Label string `json:"label"`
	// Scope is the scope: `read`, `write`, `delete` or `actions`.
	Scope string `json:"scope"`
}

// CreatedAccessToken is the answer to New token, which alone holds the token's plain text: the
// response is `Cache-Control: no-store`, and the modal shows it once.
type CreatedAccessToken struct {
	// MCPURL is the panel's MCP server, which the client connects to with the token. None in a panel
	// that serves its HTTP API alone.
	MCPURL *string `json:"mcpUrl,omitzero"`
	// PlainText is the token, which the client sends as `Authorization: Bearer ..`.
	PlainText string `json:"plainText"`
	// Token is the token as the list shows it.
	Token AccessTokenItem `json:"token"`
}

// DashboardProps is the props of a dashboard's page, `Halogen/Dashboard`. The panel's home page
// without a dashboard sends no `dashboard`, and `guide` or `hiddenResources` where they apply.
type DashboardProps struct {
	SharedProps

	// ActionBadges is the badges of the header's actions whose `countBadge` is set, by name, which
	// the page loads after it shows: an action with nothing to show has none. Absent when no action
	// that the user sees has such a badge.
	ActionBadges map[string]NavigationBadge `json:"actionBadges,omitzero"`
	// ActionStates is what each action in the page's header is for the user, by name: the header hides an
	// action without a state, and shows a disabled one with its tooltip.
	ActionStates map[string]RecordActionState `json:"actionStates,omitzero"`
	// Dashboard is the dashboard, with the widgets and header actions that the user may see.
	Dashboard Nullable[Dashboard] `json:"dashboard,omitzero"`
	// FilterErrors is the errors of the filters' values that their rules refuse, by field.
	FilterErrors Nullable[map[string]string] `json:"filterErrors,omitzero"`
	// Filters is the values of the dashboard's filters that the query string sets, by field.
	Filters Nullable[map[string]jsontext.Value] `json:"filters,omitzero"`
	// Guide is the first steps in a panel that registers no resource and no page, beside the profile
	// and a tenant's own. Absent once it registers one, whoever reads the page, and on the page of a
	// dashboard.
	Guide *HomeGuide `json:"guide,omitzero"`
	// HiddenResources is the resources that the menu leaves out because the user may not list their
	// records, only while the application runs in its framework's debug mode. Absent when it leaves out
	// none, when the host builds the menu itself, and on the page of a dashboard.
	HiddenResources []HiddenResource `json:"hiddenResources,omitzero"`
	// OptionLabels is the labels of the records that the filters' relationship selects hold, by field.
	OptionLabels Nullable[OptionLabels] `json:"optionLabels,omitzero"`
	// Breadcrumbs is a dashboard's breadcrumbs in a cluster: the cluster and the dashboard.
	Breadcrumbs []Breadcrumb `json:"breadcrumbs,omitzero"`
	// SubNavigation is the sub-navigation of the cluster that the dashboard joins: the cluster's
	// members that the user may open.
	SubNavigation []SubNavigationItem `json:"subNavigation,omitzero"`
	// SubNavigationBadges is the badges of the cluster's sub-navigation, by item URL, which the page
	// loads after it shows: none when no member of the cluster has a badge.
	SubNavigationBadges map[string]NavigationBadge `json:"subNavigationBadges,omitzero"`
	// Keyed holds the props whose keys follow a pattern: `^widget:.+$`.
	Keyed map[string]jsontext.Value `json:",embed"`
}

// Device is a session that the user is logged in with.
type Device struct {
	// Browser is the browser's name, such as `Firefox`, by the rules of
	// `conformance/vectors/user-agents.json`. Absent when they name none.
	Browser string `json:"browser,omitzero"`
	// IPAddress is the address of the session's last request.
	IPAddress string `json:"ipAddress,omitzero"`
	// IsCurrent is whether the session is the one that asks.
	IsCurrent bool `json:"isCurrent"`
	// Kind is what the device is. Absent when its user agent doesn't say.
	Kind DeviceKind `json:"kind,omitzero"`
	// LastActiveAt is when the user last opened a page or saved something with it, as an RFC 3339
	// instant. What a page loads by itself doesn't count.
	LastActiveAt string `json:"lastActiveAt"`
	// System is the operating system's name, such as `Windows`, by the same rules. Absent when they
	// name none.
	System string `json:"system,omitzero"`
}

// DeviceKind is a computer, or a phone or a tablet.
type DeviceKind string

// The values of DeviceKind.
const (
	DeviceKindDesktop DeviceKind = "desktop"
	DeviceKindMobile  DeviceKind = "mobile"
)

// DevicesState is the profile's section of the devices that the user is logged in on.
type DevicesState struct {
	// Items is the devices, this one first and then the last active. At most 50. Absent when the panel
	// can't tell them, such as when the sessions aren't in the database.
	Items []Device `json:"items,omitzero"`
	// LogoutURL is where a `DELETE` with the user's `password` logs out every device but this one.
	// Absent for a user without a password.
	LogoutURL string `json:"logoutUrl,omitzero"`
	// More is how many devices `items` leaves out.
	More int64 `json:"more,omitzero"`
}

// Discussion is what a record's View and edit pages, and a page with a discussion, tell its
// Discussion button: where the discussion answers, and the newest message, which a new message
// changes. In a panel that broadcasts, the prop is live on the context's channel, which carries the
// IDs of the messages alone.
type Discussion struct {
	// CanPost is whether the user may post and reply: the policy's `discuss`, which defaults to
	// `view`.
	CanPost *bool `json:"canPost,omitzero"`
	// Latest is the ID of the newest message that the user may read, a ULID, which orders the
	// messages: none before the first message.
	Latest *string `json:"latest,omitzero"`
	// PollingInterval is how often the open sheet asks for new messages, in seconds. A panel that
	// broadcasts needs it only while its socket isn't open.
	PollingInterval *int64 `json:"pollingInterval,omitzero"`
	// URL is the discussion's URL: `{panel}/{resource}/{key}/discussion`, or
	// `{panel}/{page}/discussion`.
	URL string `json:"url"`
}

// DiscussionAnswer is what makes a message an answer of the assistant's, whose author is the user
// who asked. The page renders its Markdown from the message's body by the assistant's rules, where an
// image is text and only an address of the panel is a link.
type DiscussionAnswer struct {
	// Read is what it was made of, once it completed.
	Read   *DiscussionAnswerRead  `json:"read,omitzero"`
	Status DiscussionAnswerStatus `json:"status"`
}

// DiscussionAnswerRead is what the model read for an answer in a discussion, as it was then: a field
// that is renamed or named later changes no earlier answer.
type DiscussionAnswerRead struct {
	// Fields is the labels of the record's fields, in the language of the user who asked.
	Fields []string `json:"fields"`
	// Messages is how many messages of the discussion, the question included.
	Messages int64 `json:"messages"`
}

// DiscussionAnswerStatus is where an answer in a discussion is: every reader sees that one is
// running, and only the user who asked sees that theirs failed.
type DiscussionAnswerStatus string

// The statuses of an answer in a discussion.
const (
	DiscussionAnswerStatusRunning   DiscussionAnswerStatus = "running"
	DiscussionAnswerStatusCompleted DiscussionAnswerStatus = "completed"
	DiscussionAnswerStatusFailed    DiscussionAnswerStatus = "failed"
)

// DiscussionAssistant is the assistant in a discussion, for a reader who may ask it.
type DiscussionAssistant struct {
	// IsAnswering is whether it answers in the discussion at the moment. It takes the next question
	// once it is done.
	IsAnswering *bool `json:"isAnswering,omitzero"`
	// Reads is the labels of the record's fields that it reads beside the messages, which every
	// reader of the discussion sees.
	Reads []string `json:"reads"`
}

// DiscussionMailState is the profile's switch of the discussions' emails, which the bell still tells
// of.
type DiscussionMailState struct {
	// Enabled is whether the panel emails the user what its discussions tell them.
	Enabled bool `json:"enabled"`
	// URL is where a `PUT` of DiscussionMailWrite turns the emails on or off.
	URL string `json:"url"`
}

// DiscussionMailWrite is the JSON body that `PUT {profile}/discussion-mail` takes.
type DiscussionMailWrite struct {
	Enabled bool `json:"enabled"`
}

// DiscussionMessage is a message of a discussion, as a reader sees it.
type DiscussionMessage struct {
	// Answer is on an answer of the assistant's alone.
	Answer *DiscussionAnswer `json:"answer,omitzero"`
	// Author is who wrote it, or who asked for an answer of the assistant's: none once their account
	// is gone.
	Author *DiscussionUser `json:"author,omitzero"`
	// Body is the Markdown as written, which only a reader who may edit the message receives, for its
	// editor. Every reader receives that of an answer.
	Body *string `json:"body,omitzero"`
	// BodyHTML is the Markdown rendered on the server and sanitized with the rich editor's
	// allow-list, without raw HTML: empty once the message is deleted, and for an answer.
	BodyHTML string `json:"bodyHtml"`
	// CanDelete is whether the reader may delete it: its author, or a moderator. For a running
	// answer, that stops it.
	CanDelete *bool `json:"canDelete,omitzero"`
	// CanEdit is whether the reader may edit it: its author. Nobody edits an answer.
	CanEdit *bool `json:"canEdit,omitzero"`
	// CreatedAt is when it was posted, in RFC 3339.
	CreatedAt string `json:"createdAt"`
	// Deleted is whether it was deleted, which leaves its place among its replies.
	Deleted *bool `json:"deleted,omitzero"`
	// EditedAt is when its author last edited it, in RFC 3339.
	EditedAt *string `json:"editedAt,omitzero"`
	// ID is the message's ID, a ULID.
	ID string `json:"id"`
	// IsMuted is whether the reader muted the thread that the message starts, with
	// `POST {context}/discussion/{message}/mute`, which a `DELETE` takes back. Absent on a reply, and
	// where the panel keeps no mutes.
	IsMuted *bool `json:"isMuted,omitzero"`
	// IsOwn is whether the reader wrote it, or asked for the answer.
	IsOwn *bool `json:"isOwn,omitzero"`
	// ParentID is the message that this one replies to, which is never a reply itself.
	ParentID *string `json:"parentId,omitzero"`
}

// DiscussionMessageWrite is the JSON body of a message, `POST {record}/discussion`, or of its edit,
// `PATCH {record}/discussion/{message}`, which keeps the message's place in its thread and sends no
// ParentID.
type DiscussionMessageWrite struct {
	// AsksAssistant is whether the message asks the assistant, which answers in its thread. A new
	// message alone asks.
	AsksAssistant *bool `json:"asksAssistant,omitzero"`
	// Body is the message, as Markdown.
	Body string `json:"body"`
	// Mentions is the keys of the users whom the message mentions.
	Mentions []RecordKey `json:"mentions"`
	// ParentID is the ID of the message that it replies to, or null for a message of its own.
	ParentID Nullable[string] `json:"parentId,omitzero"`
}

// DiscussionThread is a page of a discussion, which `GET {context}/discussion` answers: its
// messages, oldest first, up to the newest, or up to the message before which the request asked.
type DiscussionThread struct {
	// Assistant is what the assistant would read: none for a reader who may not ask it, and where the
	// resource names no fields for it.
	Assistant *DiscussionAssistant `json:"assistant,omitzero"`
	// Before is the cursor of the page of older messages, the ID of the oldest of this one: none when
	// there are no older messages.
	Before *string `json:"before,omitzero"`
	// CanPost is whether the reader may post and reply.
	CanPost *bool `json:"canPost,omitzero"`
	// Messages is the page's messages, oldest first.
	Messages []DiscussionMessage `json:"messages"`
	// Unread is how many messages of the others, the assistant's answers among them, came after the
	// one that the request said the reader saw last.
	Unread int64 `json:"unread"`
}

// DiscussionUser is a user as a discussion shows them, its messages' authors and the people that the
// mention picker offers: what the panel shows of them, never their email address.
type DiscussionUser struct {
	// AvatarURL is the URL of the user's avatar, when they have one.
	AvatarURL *string `json:"avatarUrl,omitzero"`
	// ID is the ID that the session stores.
	ID RecordKey `json:"id"`
	// Name is the user's name.
	Name string `json:"name"`
}

// EmailAuthenticationState is the user's email authentication.
type EmailAuthenticationState struct {
	// CodeLength is how many digits the mailed codes have.
	CodeLength int `json:"codeLength"`
	// IsEnabled is whether the user turned codes by email on.
	IsEnabled bool `json:"isEnabled"`
}

// ErrorDenial is what a refused page of a resource asked of the policy.
type ErrorDenial struct {
	// Label is what the user may not open, such as `Products`. Absent unless the page is the resource's list, and
	// so all of it.
	Label *string `json:"label,omitzero"`
	// PolicyMethod is the policy's method to check, as the language writes it, such as `ProductPolicy::view_any`.
	// A rule of the panel may have refused before it. Absent when the policy has no such method, which lets nobody
	// in.
	PolicyMethod *string `json:"policyMethod,omitzero"`
}

// ErrorProps is the props of the page of a visit that failed, `Halogen/Error`.
type ErrorProps struct {
	SharedProps

	// Denial is what a refused page of a resource asked, for the developer: only on a `403`, and only while the
	// application runs in its framework's debug mode. Absent everywhere else.
	Denial *ErrorDenial `json:"denial,omitzero"`
	// Description is what the page says in place of its status's words, which the panel writes for the user. Absent
	// where those say enough.
	Description *string `json:"description,omitzero"`
	// Error is the failure.
	Error PageError `json:"error"`
	// RequestID is the ID of the request, which each line that it wrote to the server's log has and its
	// `X-Request-Id` header holds. Only where the server failed, with a status from `500` on.
	RequestID *string `json:"requestId,omitzero"`
}

// HiddenResource is a resource whose records the user may not list.
type HiddenResource struct {
	// Label is its label in the menu, such as `Products`.
	Label string `json:"label"`
	// PolicyMethod is the policy's method to check, as the language writes it, such as `ProductPolicy::view_any`.
	// A rule of the panel may have refused before it. Absent when the policy has no such method, which lets nobody
	// in.
	PolicyMethod *string `json:"policyMethod,omitzero"`
}

// IdleStatus is how long the user stays logged in, from `GET {path}/idle` on a panel with an
// `idleTimeout` or a `loginSecondsLeft`. Asking isn't an activity.
type IdleStatus struct {
	// LoginSecondsLeft is the whole seconds until the login ends, whatever the user does. Absent on a
	// panel without such a limit.
	LoginSecondsLeft *int64 `json:"loginSecondsLeft,omitzero"`
	// SecondsLeft is the whole seconds until the login ends if the user does nothing. Absent on a
	// panel without an `idleTimeout`.
	SecondsLeft *int64 `json:"secondsLeft,omitzero"`
}

// HomeGuide is the first steps in an empty panel, in the words of the backend's language.
type HomeGuide struct {
	// AccessFile is the file that holds the rule of who may use the panel, from the application's
	// root.
	AccessFile string `json:"accessFile"`
	// DashboardCommand is the command that writes a home dashboard.
	DashboardCommand string `json:"dashboardCommand"`
	// DocsURL is the page of the docs that starts from an empty panel.
	DocsURL string `json:"docsUrl"`
	// IsLocal is whether the application runs in its local environment. Absent anywhere else.
	IsLocal *bool `json:"isLocal,omitzero"`
	// ResourceCommand is the command that writes a resource.
	ResourceCommand string `json:"resourceCommand"`
}

// HostPageProps is the props of a host's custom page, which keeps the component name it registers:
// the shared props, its title, its content's width, the header actions that the user may see, the
// breadcrumbs and sub-navigation of the cluster that it joins, and its own `props`, which its
// `Props` serializes: an extension point.
type HostPageProps struct {
	SharedProps

	// Title is the page's title.
	Title string `json:"title"`
	// MaxContentWidth is how wide the content is at most, when the page sets its own width.
	MaxContentWidth Nullable[Width] `json:"maxContentWidth,omitzero"`
	// Props is the page's own props, as its `Props` serializes them.
	Props jsontext.Value `json:"props"`
	// HeaderActions is the actions in the page's header that the user sees.
	HeaderActions []ActionItem `json:"headerActions"`
	// ActionBadges is the badges of the header's actions whose `countBadge` is set, by name, which
	// the page loads after it shows: an action with nothing to show has none. Absent when no action
	// that the user sees has such a badge.
	ActionBadges map[string]NavigationBadge `json:"actionBadges,omitzero"`
	// ActionStates is what each action in the page's header is for the user, by name: the header hides an
	// action without a state, and shows a disabled one with its tooltip.
	ActionStates map[string]RecordActionState `json:"actionStates,omitzero"`
	// Breadcrumbs is a cluster's page's breadcrumbs: the cluster and the page.
	Breadcrumbs []Breadcrumb `json:"breadcrumbs,omitzero"`
	// SubNavigation is the sub-navigation of the cluster that the page joins: the cluster's members
	// that the user may open.
	SubNavigation []SubNavigationItem `json:"subNavigation,omitzero"`
	// SubNavigationBadges is the badges of the cluster's sub-navigation, by item URL, which the page
	// loads after it shows: none when no member of the cluster has a badge.
	SubNavigationBadges map[string]NavigationBadge `json:"subNavigationBadges,omitzero"`
}

// MultiFactorAuthenticationProviderState is a provider of the host's or a plugin's own, such as
// codes by text message, as the user has it.
type MultiFactorAuthenticationProviderState struct {
	// Actions is the actions that the user may run on the provider, such as setting it up or turning
	// it off, which `POST {panel}/multi-factor-authentication/{id}/actions/{action}` runs.
	Actions []Action `json:"actions,omitzero"`
	// ID is the provider's ID among the panel's providers, which its actions' URLs name.
	ID string `json:"id"`
	// IsEnabled is whether the user turned the provider on.
	IsEnabled bool `json:"isEnabled"`
	// Label is the provider's name, as the choice between providers shows it.
	Label string `json:"label"`
}

// MultiFactorAuthenticationState is the user's multi-factor authentication, by provider, which the
// profile's section and the set-up page show and change. A provider that the panel doesn't offer is
// left out.
type MultiFactorAuthenticationState struct {
	// App is codes from an authenticator app.
	App *AppAuthenticationState `json:"app,omitzero"`
	// ConfirmURL is the confirm page, which a user who hasn't confirmed it's them recently passes
	// before they change a factor.
	ConfirmURL string `json:"confirmUrl"`
	// Email is codes by email.
	Email *EmailAuthenticationState `json:"email,omitzero"`
	// IsRequired is whether the panel requires the user to keep a provider on.
	IsRequired bool `json:"isRequired"`
	// Passkeys is the user's passkeys.
	Passkeys []RegisteredPasskey `json:"passkeys,omitzero"`
	// Providers is the host's and the plugins' own providers, in the panel's order, each with the
	// actions that manage it for the user.
	Providers []MultiFactorAuthenticationProviderState `json:"providers,omitzero"`
}

// MultiFactorChallengeInput is what the user answers a provider's challenge with.
//
// Its branches share one struct, told apart by type.
type MultiFactorChallengeInput struct {
	Type MultiFactorChallengeInputType `json:"type"`
	// Length is how many digits the code has.
	Length *int `json:"length,omitzero"`
}

// MultiFactorChallengeProvider is a provider of a multi-factor challenge, as the page offers it.
type MultiFactorChallengeProvider struct {
	// ID is the provider's ID, which the answer names.
	ID string `json:"id"`
	// Input is what the user answers it with.
	Input MultiFactorChallengeInput `json:"input"`
	// Label is what the choice between providers calls it, such as "Authenticator app".
	Label string `json:"label"`
}

// NewAccessTokenOptions is what New token offers the user: the scopes and resources that they
// reach, and the lifetimes that the panel allows.
type NewAccessTokenOptions struct {
	// ConfirmURL is the confirm page, which a user who hasn't confirmed it's them recently passes
	// first.
	ConfirmURL string `json:"confirmUrl"`
	// DefaultExpiresInDays is the lifetime that the modal starts on, in days.
	DefaultExpiresInDays int `json:"defaultExpiresInDays"`
	// ExpiresInDays is the lifetimes that the user picks from, in days, the shortest first. Every
	// token expires.
	ExpiresInDays []int `json:"expiresInDays"`
	// Resources is the resources that the user reaches, which the token covers all of unless the user
	// picks some.
	Resources []AIResourceOption `json:"resources"`
	// Scopes is the scopes that some resource the user reaches allows, from the least privileged:
	// `read` alone for a user who only reads.
	Scopes []string `json:"scopes"`
	// Tenants is the user's tenants, which the token works in all of, and in those that the user
	// joins later, unless the user picks some. Nil in a panel without tenants.
	Tenants []AITenantOption `json:"tenants,omitzero"`
}

// OAuthAuthorizeProps is the props of the consent page, `Halogen/OAuth/Authorize`, where a
// logged-in user lets a client act as them at one of the panel's servers, its MCP server or its HTTP
// API: it names the client, the server and where the client sends the user back, lists the scopes it
// asks for, which the user may untick, and the resources and the tenants that the user may narrow
// them to, before Allow or Deny.
type OAuthAuthorizeProps struct {
	SharedProps

	// Client is the client that asks.
	Client OAuthClientInfo `json:"client"`
	// IsStepUp is whether the user let the client in before, at this server or another, so that the
	// page asks only for what the client adds: a step-up.
	IsStepUp bool `json:"isStepUp"`
	// RedirectURI is where the client sends the user back, exactly as it registered it.
	RedirectURI string `json:"redirectUri"`
	// Request is the pending authorization request that the answer is for, which the server takes
	// once.
	Request string `json:"request"`
	// Resources is the resources that the user may narrow the scopes to, by their slugs, all of them
	// unless the user picks some.
	Resources []ConsentResource `json:"resources"`
	// Scopes is the scopes that the client asks for, in their order from the least to the most
	// privileged. One that the client holds at any of the panel's servers shows as granted.
	Scopes []ConsentScope `json:"scopes"`
	// SelectedResources is the resources that the request narrowed its scopes to already, which the
	// page starts with, or none for every resource.
	SelectedResources []string `json:"selectedResources"`
	// SelectedTenants is the keys of the tenants that the user limited the client to before, which
	// the page starts with, or nil for a client that works wherever the user does.
	SelectedTenants []string `json:"selectedTenants,omitzero"`
	// Server is the server that the client asks to act at.
	Server OAuthServer `json:"server"`
	// TenantOptions is the user's tenants, which the client works in all of, and in those that the
	// user joins later, unless the user picks some. Nil in a panel without tenants.
	TenantOptions []AITenantOption `json:"tenantOptions,omitzero"`
	// URL is where the answer posts, as `{ request, allow, scopes, resources, tenants }`.
	URL string `json:"url"`
}

// OAuthClientInfo is the client that asks for a user's consent, from its metadata document or its
// registration.
type OAuthClientInfo struct {
	// ClientURI is the client's home page, when its metadata names one.
	ClientURI *string `json:"clientUri,omitzero"`
	// Host is the host of the client's ID, or of its redirect URI for a registered client, such as
	// `claude.ai`, which the user checks the name against.
	Host string `json:"host"`
	// LogoURI is the client's logo, when its metadata names one.
	LogoURI *string `json:"logoUri,omitzero"`
	// Name is the client's name, such as `Claude`.
	Name string `json:"name"`
}

// OAuthServer is a server of the panel that a client asks to act at.
type OAuthServer struct {
	// Label is its name, such as `HTTP API` or `MCP server of The Forge`.
	Label string `json:"label"`
	// URL is its URL, which the token is bound to (RFC 8707).
	URL string `json:"url"`
}

// PageError is why a visit failed, as the error page tells it.
type PageError struct {
	// Message is the error's message, which a `402`, a `403` and a `410` show, since the policy or the panel
	// writes it for the user.
	Message string `json:"message"`
	// Status is the response's status, such as `404`.
	Status int `json:"status"`
}

// ActionRecord is the record that the actions of a record page's header run on, at its resource's own
// URLs.
type ActionRecord struct {
	// Key is the record's route key.
	Key string `json:"key"`
	// ModelLabel is what one record of the resource is called, which Delete's confirmation names.
	ModelLabel string `json:"modelLabel"`
	// Resource is the resource's slug, which a nested resource's starts with its parent record's path.
	Resource string `json:"resource"`
	// Title is the record's title.
	Title string `json:"title"`
}

// PagesShowProps is the props of a schema page, `Halogen/Pages/Show`.
type PagesShowProps struct {
	SharedProps

	// AccountDeletion is the profile's section that deletes the user's account, when the panel has it.
	AccountDeletion Nullable[AccountDeletionState] `json:"accountDeletion,omitzero"`
	// ActionBadges is the badges of the header's actions whose `countBadge` is set, by name, which
	// the page loads after it shows: an action with nothing to show has none. Absent when no action
	// that the user sees has such a badge.
	ActionBadges map[string]NavigationBadge `json:"actionBadges,omitzero"`
	// ActionRecord is the record that the header's actions run on, when a record page shows any.
	// Without it they run on no record, at the page's own URL.
	ActionRecord *ActionRecord `json:"actionRecord,omitzero"`
	// ActionStates is what each action in the page's header is for the user, by name: the header hides an
	// action without a state, and shows a disabled one with its tooltip.
	ActionStates map[string]RecordActionState `json:"actionStates,omitzero"`
	// AIAccess is the user's AI access, which the form's `AiAccess` component shows, when it places
	// one.
	AIAccess Nullable[AIAccessState] `json:"aiAccess,omitzero"`
	// Breadcrumbs is a record page's breadcrumbs, its resource's list, its record and the page itself,
	// or a cluster's page's, the cluster and the page.
	Breadcrumbs []Breadcrumb `json:"breadcrumbs,omitzero"`
	// Devices is the profile's section of the devices that the user is logged in on. Absent on another
	// page, for a user who acts as another, and when the panel leaves it out.
	Devices Nullable[DevicesState] `json:"devices,omitzero"`
	// Discussion is the page's discussion, when it has one.
	Discussion Nullable[Discussion] `json:"discussion,omitzero"`
	// DiscussionMail is the profile's switch of the discussions' emails, in a panel that sends them and
	// keeps what a user muted.
	DiscussionMail Nullable[DiscussionMailState] `json:"discussionMail,omitzero"`
	// DownloadURLs is the signed URLs that download the files of the mounted data's `downloadable` fields,
	// under their original names where the field keeps them.
	DownloadURLs FileURLs `json:"downloadUrls"`
	// EntryURLs is the URLs that the entries link to, by name.
	EntryURLs map[string]string `json:"entryUrls"`
	// FileDetails is the files of the form's `openable` file fields, which open over the page.
	// Absent when none is `openable`.
	FileDetails FileDetailsByPath `json:"fileDetails,omitzero"`
	// FileURLs is the URLs of the files that the mounted data's file fields hold.
	FileURLs FileURLs `json:"fileUrls"`
	// FooterWidgets is the widgets below the page's content that the user may see.
	FooterWidgets []Widget `json:"footerWidgets"`
	// FormActions is what each of the form's actions that run on the server is for the user, by name.
	FormActions map[string]RecordActionState `json:"formActions"`
	// HeaderWidgets is the widgets above the page's content that the user may see.
	HeaderWidgets []Widget `json:"headerWidgets"`
	// IsProfile is whether the page is the panel's profile, which the form that changes the user's
	// password follows.
	IsProfile bool `json:"isProfile"`
	// MultiFactorAuthentication is the profile's section of the user's multi-factor authentication,
	// when the panel has it.
	MultiFactorAuthentication Nullable[MultiFactorAuthenticationState] `json:"multiFactorAuthentication,omitzero"`
	// OptionLabels is the labels of the records that the form's relationship selects hold, by field.
	OptionLabels Nullable[OptionLabels] `json:"optionLabels,omitzero"`
	// Page is the page, with its form as the user may see it and the header actions they may run.
	Page Page `json:"page"`
	// Record is the data that the page's `mount` gives its form, with only the form's fields and its
	// entries' states, or none when it mounts nothing.
	Record Nullable[ResourceRecord] `json:"record,omitzero"`
	// SubNavigation is a record page's sub-navigation, the pages of its record that the user may open,
	// or a cluster's page's, the cluster's members that the user may open.
	SubNavigation []SubNavigationItem `json:"subNavigation,omitzero"`
	// SubNavigationBadges is the badges of the sub-navigation, by item URL, which the page loads
	// after it shows: a record page's are those of the resources nested under its record, and a
	// cluster's page's those of the cluster's members. None when no item has a badge.
	SubNavigationBadges map[string]NavigationBadge `json:"subNavigationBadges,omitzero"`
	// Table is the page's table, under its form, whose state lives under `table` in the query string:
	// none when the page has no table.
	Table Nullable[TableWidgetData] `json:"table,omitzero"`
	// WithoutPasswordLogin is whether the panel takes no password at its login, so the profile leaves out
	// the form that changes the user's.
	WithoutPasswordLogin bool `json:"withoutPasswordLogin,omitzero"`
	// Keyed holds the props whose keys follow a pattern: `^widget:.+$`.
	Keyed map[string]jsontext.Value `json:",embed"`
}

// PasswordConfirmation is how a user confirms it's them: with their password,
// or with their second factor when they turned one on. The confirm page has it
// among its props, and answers it alone to a request that expects JSON and
// isn't an Inertia visit, which the dialog over an action that asks for a
// confirmation makes.
type PasswordConfirmation struct {
	// CancelURL is the page that the user returns to without confirming: the one the action ran from.
	CancelURL string `json:"cancelUrl"`
	// HasPassword is whether the user has a password, which the page asks for without a second
	// factor. False for every user of a panel without a password login. With neither, the page offers
	// to log in again, since a recent login then confirms it's them.
	HasPassword bool `json:"hasPassword"`
	// HasRecovery is whether the user may answer with one of their recovery codes instead.
	HasRecovery bool `json:"hasRecovery"`
	// PasskeyOptions is the options of the passkey ceremony, which the browser passes to
	// `navigator.credentials.get`, when the provider is a passkey.
	PasskeyOptions jsontext.Value `json:"passkeyOptions,omitzero"`
	// Provider is the second factor that the page asks for, by its ID, when the user has one.
	Provider Nullable[string] `json:"provider,omitzero"`
	// Providers is the second factors that the user turned on, in the panel's order, which the page
	// asks for instead of the password, and offers a choice between when there are several. None asks
	// for the password.
	Providers []MultiFactorChallengeProvider `json:"providers"`
	// ResendURL is where "Send a new code" posts, when the provider sends its
	// codes, as email authentication does. It answers as `url` does, with a
	// `202`.
	ResendURL Nullable[string] `json:"resendUrl,omitzero"`
	// URL is where the answer posts, as `{ password }`, or `{ provider, code }`
	// or `{ recovery_code }` for a second factor. A wrong one's error names the
	// field that it sent. A right one gets a `201` without a body when the
	// request expects JSON and isn't an Inertia visit, and a redirect
	// otherwise.
	URL string `json:"url"`
}

// PasswordConfirmationStatus is whether the user confirmed it's them within the panel's timeout,
// from `GET {passwordConfirmationUrl}/status`. The renderer asks before it runs an action that
// requires it.
type PasswordConfirmationStatus struct {
	// Confirmed is whether an action that requires a confirmation runs without another.
	Confirmed bool `json:"confirmed"`
}

// RegisteredPasskey is a passkey that the user registered.
type RegisteredPasskey struct {
	// CreatedAt is when the user registered it, as an RFC 3339 instant.
	CreatedAt string `json:"createdAt"`
	// ID is the credential's ID, which removing it names.
	ID string `json:"id"`
	// LastUsedAt is when it last passed a challenge.
	LastUsedAt *string `json:"lastUsedAt,omitzero"`
	// Name is what the user called it.
	Name string `json:"name"`
}

// RelationManagerTab is a relation manager's tab under a record's edit and View pages, which their
// `relationManagers` prop lists.
type RelationManagerTab struct {
	// Icon is the icon before the tab's text.
	Icon Icon `json:"icon,omitzero"`
	// Label is the tab's text.
	Label string `json:"label"`
	// Managers is a group's managers, one under the other in its tab.
	Managers []RelationManagerTab `json:"managers,omitzero"`
	// Name is the relation's name, which is also the tab's key.
	Name string `json:"name"`
}

// RelationManagerTable is a relation manager's table, the page's prop `relationManager:{relation}`:
// the manager's schema, with the header actions that the user may run, and a page of the owner's
// related records, with what the user may do to each.
type RelationManagerTable struct {
	// BulkActions is the toolbar actions that each record of the page allows, which make it
	// selectable.
	BulkActions BulkActionNames `json:"bulkActions"`
	// Can is what the user may do to each record of the page.
	Can RecordAbilities `json:"can"`
	// FilterForms is the values of the filters with a form that the query sets, by filter name, with
	// the labels of the records that they choose. A value that the form's rules refuse has none.
	// Absent for a table without such a filter.
	FilterForms map[string]FilterForm `json:"filterForms,omitzero"`
	// FilterIndicators is what the custom filters that the query sets keep, by filter name, as their
	// `indicators` say: none for a filter without them, whose chip shows its label. Absent when no
	// filter has any.
	FilterIndicators map[string][]FilterIndicator `json:"filterIndicators,omitzero"`
	// Groups is the groups of the page's records, in order, when the query groups them.
	Groups []RecordGroup `json:"groups,omitzero"`
	// HeaderActionStates is what each of the header's actions that run on the owner is for the user, by
	// name, at the owner's own URLs. An action without a state is the manager's own. Absent when the
	// header shows none.
	HeaderActionStates map[string]RecordActionState `json:"headerActionStates,omitzero"`
	// OptionLabels is the labels of the records that the create modal's relationship selects start
	// with.
	OptionLabels OptionLabels `json:"optionLabels"`
	// Query is the table's search, sort, group, filters, tab and page.
	Query TableQuery `json:"query"`
	// RecordActions is what each record action is on each record of the page.
	RecordActions RecordActionStates `json:"recordActions"`
	// RecordIconNodes is the drawings of the icons that the records' cells and record actions name, from
	// the closures of the columns and the actions.
	RecordIconNodes IconNodes `json:"recordIconNodes,omitzero"`
	// RecordURLs is where the table's `record_url` leads the rows. Absent for a table without one,
	// whose rows open the Edit action that they allow, else their View action, over the page, and lead
	// nowhere without either.
	RecordURLs RecordURLs `json:"recordUrls,omitzero"`
	// RecordVersions is the version of each record that a toolbar action requiring versions may
	// select.
	RecordVersions *RecordVersions `json:"recordVersions,omitzero"`
	// Records is the page of related records that the manager's query asks for.
	Records Records `json:"records"`
	// Resource is the manager's schema, as the user may see it.
	Resource Resource `json:"resource"`
	// Summaries is the summaries of the columns that summarize their values, when any does.
	Summaries *TableSummaries `json:"summaries,omitzero"`
}

// RecordPeek is what a cell or an entry of a relationship shows of its related record in a card,
// `GET {resource}/{key}/peek`, under the policy's `view`: the infolist of the record's View page
// with the entries that `entries[]` names, in their order, or else with every entry outside a lazy
// section.
type RecordPeek struct {
	// IconNodes is the drawings of the icons that the infolist names. Absent without one.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// Infolist is the entries, as the user may see them on the record, without an action.
	Infolist Infolist `json:"infolist"`
	// States is what the entries show.
	States EntryStates `json:"states"`
}

// RecordView is what a record's View page shows of it in a modal, `GET
// {resource}/{key}/record-view`, under the policy's `view`: the record's infolist with every
// lazy section's entries, or else its form read-only with the labels and URLs that the form shows.
type RecordView struct {
	// DownloadURLs is the signed URLs that download the files of the form's `downloadable` fields,
	// under their original names where the field keeps them, which only the form needs.
	DownloadURLs FileURLs `json:"downloadUrls,omitzero"`
	// EntryURLs is the URLs that the record's entries link to, by name.
	EntryURLs map[string]string `json:"entryUrls"`
	// FileDetails is the files of the form's `openable` file fields, which open over the page.
	// Absent when none is `openable`.
	FileDetails FileDetailsByPath `json:"fileDetails,omitzero"`
	// FileURLs is the URLs of the files that the form's file fields hold, which only the form needs.
	FileURLs FileURLs `json:"fileUrls,omitzero"`
	// LazyEntries is the states of the entries of the infolist's lazy sections, by section key.
	LazyEntries map[string]EntryStates `json:"lazyEntries,omitzero"`
	// OptionLabels is the labels of the records that the form's relationship fields have chosen,
	// which only the form needs.
	OptionLabels OptionLabels `json:"optionLabels,omitzero"`
	// Record is the record, with the states of the entries that the infolist shows outside lazy
	// sections.
	Record ResourceRecord `json:"record"`
	// Resource is the resource, as the user may see it on the record.
	Resource Resource `json:"resource"`
}

// ResourcesCreateProps is the props of a resource's create page, `Halogen/Resources/Create`.
type ResourcesCreateProps struct {
	SharedProps

	// ActionBadges is the badges of the header's actions whose `countBadge` is set, by name, which
	// the page loads after it shows: an action with nothing to show has none. Absent when no action
	// that the user sees has such a badge.
	ActionBadges map[string]NavigationBadge `json:"actionBadges,omitzero"`
	// ActionStates is what each of the header's actions is for the user, by name.
	ActionStates map[string]RecordActionState `json:"actionStates"`
	// FormActions is what each of the form's actions that run on the server is for the user, by name.
	FormActions map[string]RecordActionState `json:"formActions"`
	// HeaderActions is the header's actions that the user sees, which run on no record.
	HeaderActions []ActionItem `json:"headerActions"`
	// Heading is what the page shows above its content in place of its title, heading, subheading and
	// last breadcrumb, as the resource sets them.
	Heading *PageHeading `json:"heading,omitzero"`
	// OptionLabels is the labels of the records that the form's relationship selects start with for
	// the user.
	OptionLabels OptionLabels `json:"optionLabels"`
	// Resource is the resource, as the user may see it. A once prop: a visit from a page that has the
	// same schema leaves it out.
	Resource *Resource `json:"resource,omitzero"`
	// SubNavigation is the sub-navigation of the cluster that the resource joins.
	SubNavigation []SubNavigationItem `json:"subNavigation,omitzero"`
	// SubNavigationBadges is the badges of the cluster's sub-navigation, by item URL, which the page
	// loads after it shows: none when no member of the cluster has a badge.
	SubNavigationBadges map[string]NavigationBadge `json:"subNavigationBadges,omitzero"`
}

// ResourcesEditProps is the props of a record's edit page, `Halogen/Resources/Edit`.
type ResourcesEditProps struct {
	SharedProps

	// ActionBadges is the badges of the header's actions whose `countBadge` is set, by name, which
	// the page loads after it shows: an action with nothing to show has none. Absent when no action
	// that the user sees has such a badge.
	ActionBadges map[string]NavigationBadge `json:"actionBadges,omitzero"`
	// ActionStates is what each of the header's actions is on the record, by name.
	ActionStates map[string]RecordActionState `json:"actionStates"`
	// CanView is whether the user may open the record's View page, which its breadcrumb then links to.
	CanView bool `json:"canView"`
	// Discussion is the record's discussion, for a user who may read it, when the resource has one.
	Discussion Nullable[Discussion] `json:"discussion,omitzero"`
	// DownloadURLs is the signed URLs that download the files of the record's `downloadable` fields,
	// under their original names where the field keeps them.
	DownloadURLs FileURLs `json:"downloadUrls"`
	// EntryURLs is the URLs that the record's entries link to, by name.
	EntryURLs map[string]string `json:"entryUrls"`
	// FileDetails is the files of the form's `openable` file fields, which open over the page.
	// Absent when none is `openable`.
	FileDetails FileDetailsByPath `json:"fileDetails,omitzero"`
	// FileURLs is the URLs of the files that the record's file fields hold.
	FileURLs FileURLs `json:"fileUrls"`
	// FooterWidgets is the widgets below the form that the user may see.
	FooterWidgets []Widget `json:"footerWidgets"`
	// FormActions is what each of the form's actions that run on the server is on the record, by name.
	FormActions map[string]RecordActionState `json:"formActions"`
	// HeaderActions is the header's actions that the user sees on the record, by default the
	// built-in View and Delete.
	HeaderActions []ActionItem `json:"headerActions"`
	// HeaderWidgets is the widgets above the form that the user may see, which read the record's key.
	HeaderWidgets []Widget `json:"headerWidgets"`
	// Heading is what the page shows above its content in place of its title, heading, subheading and
	// last breadcrumb, as the resource sets them.
	Heading *PageHeading `json:"heading,omitzero"`
	// OptionLabels is the labels of the records that the record's relationship fields have chosen.
	OptionLabels OptionLabels `json:"optionLabels"`
	// Presence is the name of the record's presence channel without its `presence-` prefix, in a panel
	// that broadcasts: the form shows who else has the record open, and the field each of them is in.
	Presence Nullable[string] `json:"presence,omitzero"`
	// Record is the record, without the fields that the user may not see.
	Record ResourceRecord `json:"record"`
	// RecordNavigation is the record's neighbours in the list that the page's `list` query holds, which
	// the page asks for after it shows. Null for a list that the user can't open. A page without a `list`
	// query has none, as has a resource WithoutRecordNavigation.
	RecordNavigation Nullable[RecordNavigation] `json:"recordNavigation,omitzero"`
	// RelationManagerBadges is the badges of the managers' tabs, by relation, which the page loads
	// after it shows.
	RelationManagerBadges Nullable[map[string]NavigationBadge] `json:"relationManagerBadges,omitzero"`
	// RelationManagers is the tabs of the record's relation managers, under the form.
	RelationManagers []RelationManagerTab `json:"relationManagers"`
	// RelationManagersCombined is whether the managers' tabs follow a first tab of the record's own,
	// in one row.
	RelationManagersCombined *bool `json:"relationManagersCombined,omitzero"`
	// Resource is the resource, as the user may see it. A once prop: a visit from a page that has the
	// same schema leaves it out.
	Resource *Resource `json:"resource,omitzero"`
	// SubNavigation is the record's sub-navigation, the pages of the record that the user may open, or
	// else the sub-navigation of the cluster that the resource joins.
	SubNavigation []SubNavigationItem `json:"subNavigation,omitzero"`
	// SubNavigationBadges is the badges of the sub-navigation, by item URL, which the page loads
	// after it shows: the record's are those of the resources nested under it, and the cluster's those
	// of its members. None when no item has a badge.
	SubNavigationBadges map[string]NavigationBadge `json:"subNavigationBadges,omitzero"`
	// Keyed holds the props whose keys follow a pattern: `^widget:.+$`, `^relationManager:.+$`.
	Keyed map[string]jsontext.Value `json:",embed"`
}

// ResourcesIndexProps is the props of a resource's list, `Halogen/Resources/Index`.
type ResourcesIndexProps struct {
	SharedProps

	// ActionBadges is the badges of the header's and the toolbar's actions whose `countBadge` is set,
	// by name, which the page loads after it shows: an action with nothing to show has none. Absent
	// when no action that the user sees has such a badge.
	ActionBadges map[string]NavigationBadge `json:"actionBadges,omitzero"`
	// ActionStates is what each action of the header and the table's toolbar that runs on no record is
	// for the user, by name.
	ActionStates map[string]RecordActionState `json:"actionStates"`
	// AllSummaries is the summaries of all the records that the list's search, filters and tab match,
	// which load after the page: none for a table without any.
	AllSummaries Nullable[ColumnSummaries] `json:"allSummaries,omitzero"`
	// BoardColumns is the columns of the table's board, in order, when the query lays the list out as
	// one, whose Records hold the first ones of each column.
	BoardColumns Nullable[[]BoardColumnRecords] `json:"boardColumns,omitzero"`
	// BulkActions is the bulk actions that each record of the page allows.
	BulkActions Nullable[BulkActionNames] `json:"bulkActions,omitzero"`
	// Can is what the user may do to each record of the page, absent where Records is.
	Can RecordAbilities `json:"can,omitzero"`
	// CanCreate is whether the user may create a record.
	CanCreate bool `json:"canCreate"`
	// FilterForms is the values of the filters with a form that the query sets, by filter name, with
	// the labels of the records that they choose. A value that the form's rules refuse has none.
	// Absent for a table without such a filter.
	FilterForms map[string]FilterForm `json:"filterForms,omitzero"`
	// FilterIndicators is what the custom filters that the query sets keep, by filter name, as their
	// `indicators` say: none for a filter without them, whose chip shows its label.
	FilterIndicators map[string][]FilterIndicator `json:"filterIndicators,omitzero"`
	// Filters is the table's filters with their related records, which each visit reads again, unlike
	// the kept schema: none when the table has no relationship filter.
	Filters Nullable[[]Filter] `json:"filters,omitzero"`
	// FooterWidgets is the widgets below the table that the user may see.
	FooterWidgets []Widget `json:"footerWidgets"`
	// Groups is the groups of the page's records, in order, when the query groups them.
	Groups Nullable[[]RecordGroup] `json:"groups,omitzero"`
	// HeaderActions is the header's actions that the user sees, such as the import, which run on
	// no record.
	HeaderActions []ActionItem `json:"headerActions"`
	// HeaderWidgets is the widgets above the table that the user may see, which read its query.
	HeaderWidgets []Widget `json:"headerWidgets"`
	// Heading is what the page shows above its content in place of its title, heading, subheading and
	// last breadcrumb, as the resource sets them.
	Heading *PageHeading `json:"heading,omitzero"`
	// LazyStates is the values of the table's lazy columns, by the route key of each record and then by
	// column name, which the page asks for as its rows show: those of the page's records, or those of
	// the records whose route keys the query string's `lazy[]` names alone. Null for a table without
	// lazy columns.
	LazyStates Nullable[map[string]ResourceRecord] `json:"lazyStates,omitzero"`
	// PageSummaries is the summaries of the page's records, for the columns that summarize their
	// values: none for a table without any, and for a list with one page or one that scrolls on
	// without pages.
	PageSummaries Nullable[ColumnSummaries] `json:"pageSummaries,omitzero"`
	// Query is the table's search, sort, group, filters, tab and page, absent where Records is.
	Query *TableQuery `json:"query,omitzero"`
	// RecordActions is what each record action is on each record of the page.
	RecordActions Nullable[RecordActionStates] `json:"recordActions,omitzero"`
	// RecordIconNodes is the drawings of the icons that the records' cells and record actions name, from
	// the closures of the columns and the actions.
	RecordIconNodes IconNodes `json:"recordIconNodes,omitzero"`
	// RecordModal is what the modal that creates a record of a simple resource, or edits the record
	// that the query string's `edit` names, starts from, which the page asks for as the modal opens.
	RecordModal Nullable[RecordModal] `json:"recordModal,omitzero"`
	// RecordParents is which record each record of the page is under, when the table has a Tree and the
	// query shows it as one. Null when the records stand in flat rows: a search, a filter, a tab,
	// another sort or more records than the page holds.
	RecordParents Nullable[RecordParents] `json:"recordParents,omitzero"`
	// RecordURLs is where the rows that the table's `record_url` gives a URL lead.
	RecordURLs Nullable[RecordURLs] `json:"recordUrls,omitzero"`
	// RecordVersions is the version of each record that a bulk action requiring versions may select.
	RecordVersions Nullable[RecordVersions] `json:"recordVersions,omitzero"`
	// Records is the page of records that the query asks for, absent from the first response of a list
	// whose table is lazily loaded, which asks for it right after it paints.
	Records Records `json:"records,omitzero"`
	// Resource is the resource, as the user may see it. A once prop: a visit from a page that has the
	// same schema leaves it out.
	Resource *Resource `json:"resource,omitzero"`
	// SavedViews is the views of the list that the user may apply, which the panel's `saved_views`
	// keeps: none for a panel without them and for a table `without_saved_views`.
	SavedViews Nullable[SavedViews] `json:"savedViews,omitzero"`
	// SearchCapped is whether the search engine found more records than the list reads of it, so that
	// the search should be refined.
	SearchCapped *bool `json:"searchCapped,omitzero"`
	// Simple is whether the resource is simple: the list creates and edits its records in modals, as
	// it has no create or edit pages.
	Simple *bool `json:"simple,omitzero"`
	// SubNavigation is the sub-navigation of the page: a nested resource's parent record's, whose page
	// the list is, the cluster's that the resource joins, with its members' lenses, or else the list
	// itself and the resource's lenses, when it has any.
	SubNavigation []SubNavigationItem `json:"subNavigation,omitzero"`
	// SubNavigationBadges is the badges of the sub-navigation, by item URL, which the page loads
	// after it shows: a nested resource's parent record's are those of the resources nested under that
	// record, and the cluster's those of its members. None when no item has a badge.
	SubNavigationBadges map[string]NavigationBadge `json:"subNavigationBadges,omitzero"`
	// TabCounts is how many records each tab with a badge keeps, by name, which load after the page:
	// none when no tab counts, or when the counting fails.
	TabCounts Nullable[map[string]int64] `json:"tabCounts,omitzero"`
	// Keyed holds the props whose keys follow a pattern: `^widget:.+$`.
	Keyed map[string]jsontext.Value `json:",embed"`
}

// ResourcesRelatedProps is the props of a record's page of its related records,
// `Halogen/Resources/Related`: one relation manager of the record, alone on a page of its own,
// whose rows' and header's actions run as the manager's do in a tab.
type ResourcesRelatedProps struct {
	SharedProps

	// Breadcrumbs is the page's breadcrumbs: the owner's list, the owner record and the page itself.
	Breadcrumbs []Breadcrumb `json:"breadcrumbs"`
	// Record is the owner record's route key and title.
	Record ResourceRecord `json:"record"`
	// Relation is the manager, whose table the prop `relationManager:{name}` holds.
	Relation RelationManagerTab `json:"relation"`
	// Resource is the owner record's resource, as the user may see it. A once prop: a visit from a
	// page that has the same schema leaves it out.
	Resource *Resource `json:"resource,omitzero"`
	// SubNavigation is the owner record's sub-navigation: the pages of the record that the user may
	// open.
	SubNavigation []SubNavigationItem `json:"subNavigation,omitzero"`
	// SubNavigationBadges is the badges of the owner record's sub-navigation, by item URL, which the
	// page loads after it shows: those of the resources nested under the record. None when none of
	// them has a badge.
	SubNavigationBadges map[string]NavigationBadge `json:"subNavigationBadges,omitzero"`
	// Title is the page's title, the manager's label.
	Title string `json:"title"`
	// Keyed holds the props whose keys follow a pattern: `^widget:.+$`, `^relationManager:.+$`.
	Keyed map[string]jsontext.Value `json:",embed"`
}

// ResourcesViewProps is the props of a record's View page, `Halogen/Resources/View`: the record's
// infolist with its lazy sections' entries, or else its form read-only with the labels and URLs
// that the form shows.
type ResourcesViewProps struct {
	SharedProps

	// ActionBadges is the badges of the header's actions whose `countBadge` is set, by name, which
	// the page loads after it shows: an action with nothing to show has none. Absent when no action
	// that the user sees has such a badge.
	ActionBadges map[string]NavigationBadge `json:"actionBadges,omitzero"`
	// ActionStates is what each of the header's actions is on the record, by name.
	ActionStates map[string]RecordActionState `json:"actionStates"`
	// Activity is the record's timeline, newest first, a page at a time, which the page asks for as
	// its Activity section scrolls into view.
	Activity Nullable[ActivityPage] `json:"activity,omitzero"`
	// ActivityURL is the panel's Activity page filtered by the record, when the user may open it.
	ActivityURL Nullable[string] `json:"activityUrl,omitzero"`
	// AIAccess is the AI access of the user whom the record is, which the resource's policy's
	// `revoke_ai_access` lets an admin see and revoke here.
	AIAccess Nullable[AIAccessState] `json:"aiAccess,omitzero"`
	// CanView is whether the user may view the record, which the previews of its private files
	// require.
	CanView bool `json:"canView"`
	// Discussion is the record's discussion, for a user who may read it, when the resource has one.
	Discussion Nullable[Discussion] `json:"discussion,omitzero"`
	// DownloadURLs is the signed URLs that download the files of the form's `downloadable` fields,
	// under their original names where the field keeps them, which only the form needs.
	DownloadURLs Nullable[FileURLs] `json:"downloadUrls,omitzero"`
	// EntryURLs is the URLs that the record's entries link to, by name.
	EntryURLs map[string]string `json:"entryUrls"`
	// FileDetails is the files of the form's `openable` file fields, which open over the page.
	// Absent when none is `openable`.
	FileDetails FileDetailsByPath `json:"fileDetails,omitzero"`
	// FileURLs is the URLs of the files that the form's file fields hold, which only the form needs.
	FileURLs Nullable[FileURLs] `json:"fileUrls,omitzero"`
	// FooterWidgets is the widgets below the record that the user may see.
	FooterWidgets []Widget `json:"footerWidgets"`
	// HasActivity is whether the page shows the record's timeline of the panel's activity log, which
	// the user may see: the resource's policy's `view_activity`, or else its `view`, allows them.
	HasActivity *bool `json:"hasActivity,omitzero"`
	// HeaderActions is the header's actions that the user sees on the record, by default the
	// built-in Edit.
	HeaderActions []ActionItem `json:"headerActions"`
	// HeaderWidgets is the widgets above the record that the user may see, which read its key.
	HeaderWidgets []Widget `json:"headerWidgets"`
	// Heading is what the page shows above its content in place of its title, heading, subheading and
	// last breadcrumb, as the resource sets them.
	Heading *PageHeading `json:"heading,omitzero"`
	// LazyEntries is the states of the entries of the infolist's lazy sections that have loaded, by
	// section key.
	LazyEntries Nullable[map[string]EntryStates] `json:"lazyEntries,omitzero"`
	// OptionLabels is the labels of the records that the form's relationship fields have chosen, which
	// only the form needs.
	OptionLabels Nullable[OptionLabels] `json:"optionLabels,omitzero"`
	// Record is the record, with the states of the entries that the page shows outside lazy sections.
	Record ResourceRecord `json:"record"`
	// RecordNavigation is the record's neighbours in the list that the page's `list` query holds, which
	// the page asks for after it shows. Null for a list that the user can't open. A page without a `list`
	// query has none, as has a resource WithoutRecordNavigation.
	RecordNavigation Nullable[RecordNavigation] `json:"recordNavigation,omitzero"`
	// RelationManagerBadges is the badges of the managers' tabs, by relation, which the page loads
	// after it shows.
	RelationManagerBadges Nullable[map[string]NavigationBadge] `json:"relationManagerBadges,omitzero"`
	// RelationManagers is the tabs of the record's relation managers, which only show the related
	// records here.
	RelationManagers []RelationManagerTab `json:"relationManagers"`
	// RelationManagersCombined is whether the managers' tabs follow a first tab of the record's own,
	// in one row.
	RelationManagersCombined *bool `json:"relationManagersCombined,omitzero"`
	// Resource is the resource, as the user may see it. A once prop: a visit from a page that has the
	// same schema leaves it out.
	Resource *Resource `json:"resource,omitzero"`
	// SubNavigation is the record's sub-navigation, the pages of the record that the user may open, or
	// else the sub-navigation of the cluster that the resource joins.
	SubNavigation []SubNavigationItem `json:"subNavigation,omitzero"`
	// SubNavigationBadges is the badges of the sub-navigation, by item URL, which the page loads
	// after it shows: the record's are those of the resources nested under it, and the cluster's those
	// of its members. None when no item has a badge.
	SubNavigationBadges map[string]NavigationBadge `json:"subNavigationBadges,omitzero"`
	// Keyed holds the props whose keys follow a pattern: `^widget:.+$`, `^relationManager:.+$`.
	Keyed map[string]jsontext.Value `json:",embed"`
}

// SocialLoginProvider is a provider that the login page offers a button for, as in "Continue with
// GitHub".
type SocialLoginProvider struct {
	// Icon is the button's icon.
	Icon Icon `json:"icon,omitzero"`
	// Label is the provider's name on its button, such as `GitHub`.
	Label string `json:"label"`
	// Name is the provider's name, such as `github`.
	Name string `json:"name"`
	// URL is where the button leads: the panel's redirect to the provider.
	URL string `json:"url"`
}

// MultiFactorChallengeInputType is the kind of a [MultiFactorChallengeInput].
type MultiFactorChallengeInputType string

// The values of MultiFactorChallengeInputType.
const (
	// A code of `length` digits.
	MultiFactorChallengeInputTypeCode MultiFactorChallengeInputType = "code"
	// An assertion of one of the user's passkeys.
	MultiFactorChallengeInputTypePasskey MultiFactorChallengeInputType = "passkey"
)

// ScreensIndexProps is the props of the page that lists the saved screens, `Halogen/Screens/Index`.
type ScreensIndexProps struct {
	SharedProps

	// Screens is the user's screens, then those that others share, each in title order.
	Screens []SavedScreen `json:"screens"`
}

// ScreensShowProps is the props of a screen's page, `Halogen/Screens/Show`: a saved one, or one of a
// conversation that nobody saved.
type ScreensShowProps struct {
	SharedProps

	// Saved is what the panel keeps of it. Absent for a screen of a conversation.
	Saved *SavedScreen `json:"saved,omitzero"`
	// Source is the call that composed it, which a save names. Absent for a saved one.
	Source *ScreenSource `json:"source,omitzero"`
	// View is the screen, as the viewer sees it.
	View ScreenView `json:"view"`
}

// WidgetFailure is what the prop of a widget holds in place of its data where that failed, for the
// developer: only while the application runs in its framework's debug mode. Everywhere else,
// Inertia's `rescuedProps` names the prop and no error is sent.
type WidgetFailure struct {
	// WidgetError is the error's message.
	WidgetError string `json:"widgetError"`
}
