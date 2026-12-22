package admin

//#region forms/expressions/live-fields-2
import (
	"context"
	"strings"
	"time"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// NumberForm trims the order's number once the user stops typing for half a
// second.
func NumberForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).
			LiveDebounced(500 * time.Millisecond).
			AfterStateUpdated(func(_ context.Context, state *form.State) error {
				if number, ok := state.Get(&o.Number); ok {
					state.Set(&o.Number, strings.TrimSpace(number))
				}

				return nil
			}),
	)
}

//#endregion forms/expressions/live-fields-2
