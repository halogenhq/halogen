package admin

import (
	"context"

	"shop/models"
)

//#region integrations/access/revoke

// RevokeTokens stops every token of user, such as someone who left.
func RevokeTokens(ctx context.Context, user *models.User) error {
	id := user.AuthIdentifier()
	tokens, err := AccessTokens.List(ctx, "/admin", id)
	if err != nil {
		return err
	}
	for _, token := range tokens {
		if _, err := AccessTokens.Revoke(ctx, "/admin", id, token.ID); err != nil {
			return err
		}
	}

	return nil
}

//#endregion integrations/access/revoke
