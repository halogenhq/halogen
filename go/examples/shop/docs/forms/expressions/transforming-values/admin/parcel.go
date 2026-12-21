package admin

//#region forms/expressions/transforming-values-7
import "halogenhq.dev/halogen/form"

// ParcelInput is a parcel that an action's modal weighs, in grams.
type ParcelInput struct {
	Weight float64 `json:"weight"`
}

// ParcelWeight shows the parcel's weight in kilograms and turns what the
// user types back into grams before its rules check it.
func ParcelWeight(in *ParcelInput) *form.TextInput {
	return form.NewTextInput(&in.Weight).
		Suffix("kg").
		FormatStateFunc(func(grams any) any {
			if grams, ok := grams.(float64); ok {
				return grams / 1000
			}
			return grams
		}).
		DehydrateStateFunc(func(kg any) any {
			if kg, ok := kg.(float64); ok {
				return kg * 1000
			}
			return kg
		})
}

//#endregion forms/expressions/transforming-values-7
