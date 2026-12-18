package halogentest

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen/databasenotifications"
)

const fixtureNotificationsTable = "halogen_fixture_notifications"

// FixtureNotifications returns the users' notifications in a plugin
// module's tests and in its conformance check, kept in the table that
// FixtureMigrations creates, for users of any type. A panel with a queued
// action needs them:
//
//	halogen.NewPanel("admin", everyone).
//		DatabaseNotifications(halogentest.FixtureNotifications()).
//		Plugins(maintenance.New[user]())
func FixtureNotifications() *databasenotifications.Notifications {
	return databasenotifications.New(fixtureNotificationsTable)
}

// FixtureMigrations create the tables of the test kit's fixtures, which a
// plugin module's test application lists in laravel.Options.Migrations.
var FixtureMigrations = []db.Migration{
	{Name: "2026_12_18_000000_create_halogen_fixture_notifications_table", Run: createFixtureNotifications},
}

// The user's key is text, since the users may be of any type.
func createFixtureNotifications(ctx context.Context) error {
	return schema.Create(ctx, fixtureNotificationsTable, func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.String("user_id")
		table.JSON("data")
		table.Timestamp("read_at").Nullable()
		table.Timestamp("created_at")
		table.Index("user_id", "created_at", "id")
	})
}
