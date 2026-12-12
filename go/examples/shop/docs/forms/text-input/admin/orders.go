package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/text-input/17

// NumberForm shows a # before the order's number.
func NumberForm(o *models.Order) *form.Form {
	return form.New(form.NewTextInput(&o.Number).Prefix("#"))
}

//#endregion forms/text-input/17

//#region forms/text-input/35

// NotesForm starts a new order's notes with who took it.
func NotesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Notes).DefaultFunc(func(ctx context.Context) (string, error) {
			return "Taken by " + auth.User[models.User](ctx).Name, nil
		}),
	)
}

//#endregion forms/text-input/35
