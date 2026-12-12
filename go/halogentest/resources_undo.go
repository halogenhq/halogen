package halogentest

import (
	"testing"

	"go.laravel.com/webtest"
)

// ToastActionURL returns the endpoint offered by a toast's action.
func ToastActionURL(t testing.TB, response *webtest.Response, name string) string {
	t.Helper()
	for _, toast := range Toasts(t, response) {
		for _, action := range toast.Actions {
			if action.Name == name && action.RunURL != nil {
				return *action.RunURL
			}
		}
	}
	t.Fatalf("no toast offers %s", name)
	return ""
}

// UndoURL returns the endpoint of the toast's Undo.
func UndoURL(t testing.TB, response *webtest.Response) string {
	t.Helper()
	return ToastActionURL(t, response, "undo")
}

// AssertNoToastAction checks that no toast offers the named action.
func AssertNoToastAction(t testing.TB, response *webtest.Response, name string) {
	t.Helper()
	for _, toast := range Toasts(t, response) {
		for _, action := range toast.Actions {
			if action.Name == name {
				t.Fatalf("unexpected %s on %s", name, toast.Title)
			}
		}
	}
}
