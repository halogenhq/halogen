package admin

//#region forms/text-input/22
import (
	"context"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// NormalizeSKU writes the SKU in capitals, in the form, before the save.
type NormalizeSKU struct{}

func (NormalizeSKU) Definition(d *action.Definition[models.Product, struct{}]) *action.Definition[models.Product, struct{}] {
	return d.Label("Capitalize").Button().Tooltip("Convert the SKU to uppercase").
		RequiresConfirmation().ModalHeading("Capitalize the SKU?").
		ModalDescription("This replaces the letters in the SKU with capitals.").
		AuthorizationTooltip().RateLimit(rate.PerHour(30))
}

func (NormalizeSKU) Authorize(_ context.Context, user *models.User, _ *models.Product) error {
	if user.Role == models.RoleAdmin {
		return nil
	}

	return auth.Deny("Only an admin changes the catalog.")
}

func (NormalizeSKU) Handle(_ context.Context, state *form.State, p *models.Product, _ *models.User, _ struct{}) (*action.Result, error) {
	if sku, ok := state.Get(&p.SKU); ok {
		state.Set(&p.SKU, strings.ToUpper(sku))
	}

	return action.None(), nil
}

// NormalizedSKUForm places the action at the start of the SKU's box.
func NormalizedSKUForm(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.SKU).PrefixAction(action.NewFormAction(NormalizeSKU{})))
}

//#endregion forms/text-input/22
