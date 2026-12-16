package admin

//#region actions/placing-actions/5
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ChangeMyName changes the name of the logged-in user.
type ChangeMyName struct{}

// ChangeMyNameInput is what the action's modal collects.
type ChangeMyNameInput struct {
	Name string `json:"name"`
}

// Definition asks for the name in a modal.
func (ChangeMyName) Definition(d *action.Definition[struct{}, ChangeMyNameInput]) *action.Definition[struct{}, ChangeMyNameInput] {
	return d.Icon(schema.IconUserPen).
		Schema(func(input *ChangeMyNameInput) []form.Component {
			return []form.Component{form.NewTextInput(&input.Name).Required().MaxLength(255)}
		})
}

// Authorize lets every user change their own name.
func (ChangeMyName) Authorize(context.Context, *models.User) error {
	return nil
}

// Handle writes the name on user.
func (ChangeMyName) Handle(ctx context.Context, user *models.User, input ChangeMyNameInput) (*action.Result, error) {
	if err := model.Update(ctx, user, db.Values{"name": input.Name}); err != nil {
		return nil, err
	}

	return action.Success("Your name is changed."), nil
}

//#endregion actions/placing-actions/5
