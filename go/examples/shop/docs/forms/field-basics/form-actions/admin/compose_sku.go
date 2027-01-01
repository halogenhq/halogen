package admin

//#region forms/form-actions/input
import (
	"context"
	"fmt"
	"strings"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"shop/models"
	"shop/policies"
)

type ComposeSKUInput struct {
	Department string `json:"department"`
	Number     int32  `json:"number"`
}

// ComposeSKU builds a product code from its department and its number.
type ComposeSKU struct{}

func (ComposeSKU) Definition(d *action.Definition[models.Product, ComposeSKUInput]) *action.Definition[models.Product, ComposeSKUInput] {
	return d.Label("Compose").Button().
		ModalHeading("Compose the SKU").
		ModalSubmitActionLabel("Fill in the SKU").
		Schema(func(in *ComposeSKUInput) []form.Component {
			return []form.Component{
				form.NewTextInput(&in.Department).Required().MaxLength(3).Placeholder("AUD"),
				form.NewTextInput(&in.Number).Required().MinValue(1).MaxValue(9999),
			}
		})
}

func (ComposeSKU) Authorize(ctx context.Context, user *models.User, _ *models.Product) error {
	return policies.CreateProduct()(ctx, user)
}

func (ComposeSKU) Handle(_ context.Context, state *form.State, p *models.Product, _ *models.User, input ComposeSKUInput) (*action.Result, error) {
	state.Set(&p.SKU, fmt.Sprintf("%s-%04d", strings.ToUpper(input.Department), input.Number))

	return action.None(), nil
}

//#endregion forms/form-actions/input

func ComposedSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).PrefixAction(action.NewFormAction(ComposeSKU{})))
}
