package admin

import (
	"context"

	"shop/models"
)

//#region integrations/access/revoke

// RevokeTokens stops every token of user, such as someone who left, on behalf of by.
func RevokeTokens(ctx context.Context, by, user *models.User) error {
	id := user.AuthIdentifier()
	tokens, err := AccessTokens.List(ctx, "/admin", id)
	if err != nil {
		return err
	}
	for _, token := range tokens {
		if _, err := AccessTokens.Revoke(ctx, "/admin", by.AuthIdentifier(), id, token.ID); err != nil {
			return err
		}
	}

	return nil
}

//#endregion integrations/access/revoke
