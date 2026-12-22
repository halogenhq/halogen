package admin

//#region integrations/access/create
import (
	"context"
	"time"

	"halogenhq.dev/halogen/ai"

	"shop/models"
)

// WarehouseToken creates a token of user's for the warehouse script.
func WarehouseToken(ctx context.Context, user *models.User) (string, error) {
	token, err := AccessTokens.Create(ctx, "/admin", user.AuthIdentifier(), ai.TokenOptions{
		Name:      "Warehouse script",
		Grant:     ReadOrders(),
		ExpiresIn: 7 * 24 * time.Hour,
	})
	if err != nil {
		return "", err
	}

	return token.PlainText(), nil
}

//#endregion integrations/access/create
