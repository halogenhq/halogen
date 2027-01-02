// Package guards holds the request guard for "Using another guard".
package guards

//#region users-and-access/index/guard-1
import (
	"go.laravel.com/auth"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"shop/models"
)

func SignOn(r *web.Request) (*models.User, error) {
	id, ok := r.Session().Value[int64]("employee")
	if !ok {
		return nil, auth.ErrUserNotFound
	}

	user, err := model.Find[models.User](r, id)

	return &user, err
}

//#endregion users-and-access/index/guard-1
