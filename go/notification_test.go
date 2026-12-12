package halogen_test

import (
	"context"
	"strings"
	"testing"
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

func TestANotificationReadsAsAnInformationUntilItsStatusIsSet(t *testing.T) {
	toast := halogen.NewNotification("Export ready").Toast()
	if toast.Status != schema.StatusInfo || toast.Title != "Export ready" {
		t.Fatalf("a new notification reads %+v", toast)
	}
}

func TestANotificationsMarkdownBodyRendersOnTheServerAndLosesScript(t *testing.T) {
	toast := halogen.NewNotification("Moved").
		Body("plain").
		MarkdownBody("**Rust 2027** moves to Friday. [x](javascript:alert(1))").
		Toast()
	if toast.Body != nil || toast.BodyHTML == nil {
		t.Fatalf("the Markdown body leaves %+v", toast)
	}
	if !strings.Contains(*toast.BodyHTML, "<strong>Rust 2027</strong>") || strings.Contains(*toast.BodyHTML, "javascript:") {
		t.Errorf("the body renders %s", *toast.BodyHTML)
	}
}

func TestANotificationSetsHowItLooksAndHowLongItShows(t *testing.T) {
	toast := halogen.NewNotification("Saved").
		Status(halogen.StatusSuccess).
		Color(schema.ColorSuccess).
		Icon("send").
		IconColor(schema.ColorWarning).
		Duration(5 * time.Second).
		Actions(halogen.NewNotificationAction("Open the post").URL("/admin/posts/1/edit").MarkAsRead().Button().Icon("eye").Tooltip("Opens it")).
		Toast()
	if milliseconds, ok := toast.Duration.Milliseconds(); !ok || milliseconds != 5000 {
		t.Errorf("the toast shows for %d ms", milliseconds)
	}
	open := toast.Actions[0]
	if open.Name != "open-the-post" || !*open.ShouldMarkAsRead || open.View != schema.ActionViewButton || *open.Tooltip != "Opens it" {
		t.Errorf("the action reads %+v", open)
	}
	if persistent := halogen.NewNotification("Saved").Persistent().Toast(); *persistent.Duration != schema.NotificationDurationPersistent {
		t.Errorf("a persistent toast lasts %v", persistent.Duration)
	}
}

func TestANotificationOpensNoScript(t *testing.T) {
	script := halogen.NewNotification("Ready").Actions(halogen.NewNotificationAction("Open").URL("javascript:alert(1)"))
	err := script.Send(context.Background())
	if err == nil || !strings.Contains(err.Error(), "the open action of the notification \"Ready\" opens javascript:alert(1)") {
		t.Fatalf("a script's URL sends with %v", err)
	}
	if err := halogen.NewNotification("Ready").Actions(halogen.NewNotificationAction("Open").URL("/admin")).Send(context.Background()); err != nil {
		t.Fatalf("a relative URL fails with %v", err)
	}
	if err := databasenotifications.Message(script.Toast()).Validate(); err == nil {
		t.Fatal("the database channel stores a script's URL")
	}
}

func TestTheBellPollsAtMostEveryMillisecond(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).
		Renderer(halogentest.NewFixtureRenderer()).
		DatabaseNotifications(databasenotifications.New("notifications")).
		DatabaseNotificationsPollingInterval(time.Microsecond))
	if !strings.Contains(message, "the admin panel's database notifications can't poll more often than every millisecond") {
		t.Fatalf("the boot fails with %s", message)
	}
}

func TestAPanelsDatabaseNotificationsAreAPackageOfTheApplication(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).
		Renderer(halogentest.NewFixtureRenderer()).
		DatabaseNotifications(databasenotifications.New("notifications")))
	if !strings.Contains(message, "halogen: the admin panel shows database notifications that the application doesn't keep: list their databasenotifications value among its packages before the panel") {
		t.Fatalf("the boot fails with %s", message)
	}
}

func TestANotificationsActionRunsOverHTTPAlone(t *testing.T) {
	run := halogen.NewNotificationAction("Approve").Label("Approve it").RunURL("/admin/comments/4/actions/approve").Close()
	toast := halogen.NewNotification("New comment").Actions(run).Toast()
	if approve := toast.Actions[0]; approve.Name != "approve" || approve.Label != "Approve it" || *approve.RunURL != "/admin/comments/4/actions/approve" {
		t.Errorf("the action reads %+v", approve)
	}
	mail := halogen.NewNotification("New comment").Actions(halogen.NewNotificationAction("Approve").RunURL("mailto:ann@example.com"))
	if err := mail.Send(context.Background()); err == nil || !strings.Contains(err.Error(), `the approve action of the notification "New comment" runs at mailto:ann@example.com`) {
		t.Errorf("a run by mail sends with %v", err)
	}
	if err := databasenotifications.Message(mail.Toast()).Validate(); err == nil {
		t.Error("the database channel stores a run by mail")
	}
}
