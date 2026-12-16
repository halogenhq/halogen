package migrations

//#region users-and-access/mfa/3
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

// The secret and the recovery codes' hashes are encrypted.
var secondFactors = db.Migration{Name: "2026_12_10_015000_add_second_factors_to_users_table", Run: addSecondFactorsToUsersTable}

func addSecondFactorsToUsersTable(ctx context.Context) error {
	return schema.Alter(ctx, "users", func(table *schema.Blueprint) {
		table.Text("app_authentication_secret").Nullable()
		table.BigInteger("app_authentication_last_step").Nullable()
		table.Text("app_authentication_recovery_codes").Nullable()
		table.Boolean("has_email_authentication").Default(false)
		table.JSON("passkeys").Nullable()
	})
}

//#endregion users-and-access/mfa/3
