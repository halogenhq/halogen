package schema

// PresenceMember is a user on a record's presence channel, as the others who have the record open see
// them: what the panel shows of them, never their email address.
type PresenceMember struct {
	// AvatarURL is the URL of the user's avatar, when they have one.
	AvatarURL *string `json:"avatarUrl"`
	// ID is the ID that the session stores.
	ID RecordKey `json:"id"`
	// Name is the user's name.
	Name string `json:"name"`
}
