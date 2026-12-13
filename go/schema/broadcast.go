package schema

// CollaborationAccepted is whether the draft took an update. One that it didn't take, an initial
// update of a document that has a draft, or an update of a document whose draft is gone, tells the
// browser to sync again.
type CollaborationAccepted struct {
	// Accepted is whether the draft took the update.
	Accepted bool `json:"accepted"`
}

// CollaborationSync is a collaborative document's draft, which
// `GET {record}/fields/{name}/collaboration` answers: with `?state_vector=`, a Yjs state vector in
// base64, what the draft holds beyond it, or else the whole draft.
type CollaborationSync struct {
	// Update is the update, in Yjs's first encoding and base64, or `null` when the document has no
	// draft yet.
	Update *string `json:"update"`
}

// CollaborationUpdate is an update of a collaborative document that a browser sends:
// `POST {record}/fields/{name}/collaboration`, which [CollaborationAccepted] answers.
type CollaborationUpdate struct {
	// Initial is whether the update is the document's first content, from the field's saved value,
	// which starts its draft unless another browser started it first.
	Initial *bool `json:"initial,omitzero"`
	// Update is the update, in Yjs's first encoding and base64.
	Update string `json:"update"`
}

// CollaborationUpdated is what the others' browsers hear of an update that a browser sent, as the
// message `halogen.collaboration` on the document's channel: the update itself while it is small, or
// `null` for one too big for a broadcast, which each browser then fetches as [CollaborationSync] by
// its state vector.
type CollaborationUpdated struct {
	// Update is the update, in Yjs's first encoding and base64.
	Update *string `json:"update"`
}

// DiscussionChanged is the event `DiscussionChanged`: a message of a discussion was posted, edited
// or deleted, on the channel of the discussion's record or resource. Each page that shows the
// discussion reloads it.
type DiscussionChanged struct {
	// Message is the message's ID.
	Message string `json:"message"`
}

// DiscussionPosted is what a post or an edit answers: the message as its author sees it, and the
// users whom it mentioned and who weren't notified, since they may not read the discussion, or don't
// exist, by the IDs that the request sent.
type DiscussionPosted struct {
	// Message is the message.
	Message DiscussionMessage `json:"message"`
	// Unnotified is the mentioned users who weren't notified.
	Unnotified []RecordKey `json:"unnotified"`
}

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
