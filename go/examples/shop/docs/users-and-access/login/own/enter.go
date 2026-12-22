package admin

//#region users-and-access/login/record-login
import (
	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"

	"shop/models"
)

func enterPanel(r *web.Request, user *models.User) *web.Response {
	if err := auth.Login(r, user, false); err != nil {
		return web.Fail(err)
	}
	accounts.RecordLogin(r, user)

	return auth.RedirectIntended("/admin")
}

//#endregion users-and-access/login/record-login
