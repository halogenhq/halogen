// Package halogen provides open-source admin panels for Laravel. It is
// Halogen for Laravel Go: resources are declared with typed builders over a
// model's fields and guarded by your policies, and a renderer draws them from
// the schema that Halogen's contract describes.
//
// A panel is a Laravel package, which bootstrap/app.go lists in
// laravel.Options.Packages. It registers the renderer that draws it, the
// value that a renderer's package constructs. The panel takes the ability
// that lets its users in as the policy's function, and its resources' forms
// and tables as functions over a probe, a zero value of the model, so that
// each builder names a column by a pointer to its field, as
// form.NewTextInput(&p.Name) does: the compiler checks the field, and the
// panel resolves it to its column when it registers. The package's example
// shows a panel with one resource.
//
// The module is untagged until Halogen 0.5.0, when go/v0.5.0 tags it. Start
// with https://halogenhq.dev/go/docs/main/getting-started/installation.
package halogen
