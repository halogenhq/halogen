package halogentest

import (
	"fmt"
	"testing"

	"go.laravel.com/eventtest"

	"halogenhq.dev/halogen"
)

// WriteEvent is the event of a write of a resource or of a page's form,
// which a panel dispatches inside the write's transaction, but for
// FilesNotDeleted, which follows its commit.
type WriteEvent interface {
	halogen.RecordCreated | halogen.RecordUpdated | halogen.RecordDeleted | halogen.FilesNotDeleted | halogen.PageSaved
}

// SecurityEvent is the event of a moment of a panel's security, such as a
// failed login.
type SecurityEvent interface {
	AccountEvent | AIEvent | halogen.LoginFailed | halogen.Lockout | halogen.LoggedIn | halogen.LoggedOut |
		halogen.LoggedOutForInactivity | halogen.LoginExpired |
		halogen.SecondFactorChanged | halogen.RecoveryCodesRegenerated | halogen.SecondFactorFailed |
		halogen.PasswordResetRequested | halogen.PasswordReset | halogen.PasswordChanged |
		halogen.OtherDevicesLoggedOut | halogen.AuthorizationDenied | halogen.ExportDownloaded | halogen.ImportStarted |
		halogen.ImportEnded | halogen.AIToolCalled
}

// AssertWriteEvent fails t unless the panel dispatched a write event of type
// E that match accepts, as Laravel's event fake recorded it:
//
//	events := eventtest.New(client)
//	client.Patch("/admin/products/1", body).AssertRedirect("/admin/products/1/edit")
//	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordUpdated) bool {
//		change, ok := e.Change("name")
//		return ok && string(change.New) == `"Mug"`
//	})
//
// Inside a database transaction, the fake records an event when the
// transaction commits, so a write that rolled back dispatched none.
func AssertWriteEvent[E WriteEvent](t testing.TB, events *eventtest.Fake, match func(E) bool) {
	t.Helper()
	assertDispatched(t, "write", events, match)
}

// AssertSecurityEvent fails t unless the panel dispatched a security event
// of type E that match accepts, as Laravel's event fake recorded it:
//
//	halogentest.AssertSecurityEvent(t, events, func(e halogen.LoginFailed) bool {
//		return e.Login == "ann@example.com"
//	})
func AssertSecurityEvent[E SecurityEvent](t testing.TB, events *eventtest.Fake, match func(E) bool) {
	t.Helper()
	assertDispatched(t, "security", events, match)
}

func assertDispatched[E any](t testing.TB, kind string, events *eventtest.Fake, match func(E) bool) {
	t.Helper()
	recorded := events.Dispatched[E]()
	for _, event := range recorded {
		if match(event) {
			return
		}
	}
	t.Errorf("halogentest: no %s event %s matches; the panel dispatched %d: %+v", kind, fmt.Sprintf("%T", *new(E)), len(recorded), recorded)
}
