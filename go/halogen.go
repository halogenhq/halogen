// Package halogen provides open-source admin panels for Laravel Go, declared
// in typed code and guarded by your policies. It is the Go edition of
// Halogen, which also has a Laravel Rust edition: resources are declared with
// typed builders over a model's fields, and a renderer draws them from the
// schema that Halogen's contract describes.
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
// Halogen 0.5 runs on Laravel for Go 0.4, go.laravel.com v0.4.0. Start with
// https://halogenhq.dev/go/docs/0.x/getting-started/installation.
package halogen
