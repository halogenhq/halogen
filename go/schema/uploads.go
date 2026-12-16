package schema

// FileVisibility is who may download a stored file: anyone with its URL, or
// only the holders of a signed URL that expires. A field, a column or an
// entry that sets none takes its disk's: public for the disk named public,
// private for any other.
type FileVisibility string

// The values of FileVisibility.
const (
	// A file at a URL that anyone may open.
	FileVisibilityPublic FileVisibility = "public"
	// A file at a signed URL that lasts 30 minutes.
	FileVisibilityPrivate FileVisibility = "private"
)

// UploadRequest is the query string of `POST {panel}/uploads`, whose multipart form holds the `file`
// alone: what the upload is for and the field that takes the file, which the server authorizes
// before it reads the body.
type UploadRequest struct {
	UploadTarget

	// Field is the field's path, such as `cover`, a repeater item's `speakers.headshot` or a builder
	// block's `sections.sponsor.logo`.
	Field string `json:"field"`
}

// UploadTarget is what an upload is for, which its token binds to: a resource's form, with Record on
// a record's edit page, or the modal of one of its actions, with Record for an action that runs on
// one; or with Page, a page's form by its path under the panel, with Action for the modal of one of
// a schema page's header actions.
type UploadTarget struct {
	// Action is the action's name, such as `upload-slides`, or a footer action's after its parent's,
	// as `publish.schedule-post`.
	Action string `json:"action,omitzero"`
	// Page is a schema page's slug, a record page's path on its record, as `posts/12/seo-preview`, or
	// empty for the panel's home dashboard.
	Page *string `json:"page,omitzero"`
	// Record is the route key of the record that the form edits or the action runs on.
	Record string `json:"record,omitzero"`
	// Resource is the resource's slug.
	Resource string `json:"resource,omitzero"`
}

// UploadToken is what an upload answers: the token that the form submits in the file's place,
// opaque to the browser.
type UploadToken struct {
	Token string `json:"token"`
}
