// Package halogen provides open-source admin panels for Laravel Go, declared
// in typed code and guarded by your policies. It is the Go edition of
// Halogen, which also has a Laravel Rust edition: resources are declared with
// typed builders over a model's fields, and a renderer draws them from the
// schema that Halogen's contract describes.
//
// A panel is a Laravel package, which bootstrap/app.go installs beside the
// renderer that draws it, the value that a renderer's package constructs:
//
//	laravel.Options{
//		Packages: []laravel.Package{
//			renderer,
//			halogen.NewPanel("admin", policies.ViewPanel).
//				Renderer(renderer).
//				Resources(admin.Products()),
//		},
//	}
//
// A resource takes its form and its table as functions over a probe, a zero
// value of its model, so that each builder names a column by a pointer to its
// field, as form.NewTextInput(&p.Name) does: the compiler checks the field,
// and the panel resolves it to its column when it registers.
//
// The Go edition is untagged until it matches the Rust edition. Start with
// https://halogenhq.dev/go/docs/main/getting-started/installation.
package halogen

import "halogenhq.dev/halogen/schema"

// Operation is the page a form is on, for setters such as RequiredOn and
// HiddenOn: its create page, its edit page, or the View page, which shows it
// read-only.
type Operation = schema.Operation

// The pages a form is on.
const (
	OperationCreate = schema.OperationCreate
	OperationEdit   = schema.OperationEdit
	OperationView   = schema.OperationView
)

// Status is how a toast reads: its color and icon.
type Status = schema.Status

// The ways a toast reads.
const (
	StatusSuccess = schema.StatusSuccess
	StatusWarning = schema.StatusWarning
	StatusDanger  = schema.StatusDanger
	StatusInfo    = schema.StatusInfo
)
