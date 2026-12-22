package halogentest

import (
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/broadcast"
	"go.laravel.com/broadcasttest"
	"go.laravel.com/notificationtest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/schema"
)

// AssertDatabaseNotificationSent fails t unless a notification of type T
// stored one that match accepts in user's notifications, through Laravel's
// notification fake:
//
//	notifications := notificationtest.New(client)
//	// ... the editor publishes the writer's post ...
//	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, writer, func(n schema.Notification) bool {
//		return n.Title == "Published"
//	})
//
// T is *halogen.Notification for one that SendToDatabase sent, or the
// application's own notification whose messages include Halogen's. A
// notification sent at once counts as one queued.
func AssertDatabaseNotificationSent[T any](t testing.TB, fake *notificationtest.Fake, user auth.Authenticatable, match func(schema.Notification) bool) {
	t.Helper()
	var stored []string
	for _, sent := range fake.Sent[T]() {
		message, ok := sent.Message[databasenotifications.Message]()
		if !ok || !sent.To(user) {
			continue
		}
		if match(schema.Notification(message)) {
			return
		}
		stored = append(stored, encoded(message))
	}
	t.Errorf("no %T in user %s's notifications matches; theirs were: %s", *new(T), user.AuthIdentifier(), notificationsListed(stored))
}

// AssertDatabaseNotificationNotSent fails t when a notification of type T
// reached user's notifications.
func AssertDatabaseNotificationNotSent[T any](t testing.TB, fake *notificationtest.Fake, user auth.Authenticatable) {
	t.Helper()
	var stored []string
	for _, sent := range fake.Sent[T]() {
		if message, ok := sent.Message[databasenotifications.Message](); ok && sent.To(user) {
			stored = append(stored, encoded(message))
		}
	}
	if len(stored) > 0 {
		t.Errorf("user %s's notifications got %T: %s", user.AuthIdentifier(), *new(T), notificationsListed(stored))
	}
}

// AssertNotificationBroadcast fails t unless a notification titled title was
// broadcast to user with Notification.Broadcast, on their private channel
// halogen-user.{key}, or halogen-user.{type}.{key} in an application whose
// panels have users of several types, through Laravel's broadcast fake.
func AssertNotificationBroadcast(t testing.TB, fake *broadcasttest.Fake, user auth.Authenticatable, title string) {
	t.Helper()
	kind := reflect.TypeOf(user)
	if kind.Kind() == reflect.Pointer {
		kind = kind.Elem()
	}
	channel := "private-halogen-user." + user.AuthIdentifier()
	channels := []string{channel}
	short, whole := registry.TypeNames(kind)
	for _, name := range []string{short, whole} {
		if name != "" {
			channels = append(channels, "private-halogen-user."+name+"."+user.AuthIdentifier())
		}
	}
	var heard []string
	for _, sent := range fake.Named("halogen.notification") {
		if !slices.ContainsFunc(sent.Channels, func(c broadcast.Channel) bool { return slices.Contains(channels, c.String()) }) {
			continue
		}
		var toast schema.Notification
		if err := json.Unmarshal(sent.Data, &toast); err != nil {
			t.Fatalf("a notification broadcast on %s doesn't decode: %v", channel, err)
		}
		if toast.Title == title {
			return
		}
		heard = append(heard, string(sent.Data))
	}
	t.Errorf("no notification titled %q was broadcast on %s; the notifications there were: %s", title, channel, notificationsListed(heard))
}

func encoded(message any) string {
	text, err := json.Marshal(message)
	if err != nil {
		return fmt.Sprint(message)
	}

	return string(text)
}

func notificationsListed(lines []string) string {
	if len(lines) == 0 {
		return "none"
	}

	return "\n\t" + strings.Join(lines, "\n\t")
}

// Toasts returns the toasts that response's page shows, which the request
// that led to it flashed, such as a run's with its links, checked against
// the contract.
func Toasts(t testing.TB, response *webtest.Response) []schema.Notification {
	t.Helper()

	return readToasts(t, response)
}
