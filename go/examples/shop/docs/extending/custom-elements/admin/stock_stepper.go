// Package admin holds the stock stepper drawn as a custom element, of the Go
// edition's page "Integrate custom elements"
// (docs/go/extending/custom-elements.md).
package admin

//#region extending/custom-elements/2
import "halogenhq.dev/halogen/form"

// StockStepperProps is what the StockStepper element receives besides its
// field's props, which resources/js/halogen/stock-stepper.schema.json
// describes.
type StockStepperProps struct {
	// Step is how many units one press of a button adds or takes away.
	Step int `json:"step"`
}

// StockStepper returns the form field of field, a product's stock, whose
// control the StockStepper element draws.
func StockStepper(field *int) *form.CustomField {
	return form.NewCustomField(field, "StockStepper").Props(StockStepperProps{Step: 1})
}

//#endregion extending/custom-elements/2
