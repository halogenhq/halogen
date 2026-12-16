// Package admin holds the samples of the Go edition's page "Integrate
// custom fields, columns and entries"
// (docs/go/extending/custom-components.md).
package admin

//#region extending/custom-components/2
import "halogenhq.dev/halogen/form"

// StockStepperProps is what the StockStepper control receives besides its
// field's props.
type StockStepperProps struct {
	// Step is how many units one press of a button adds or takes away.
	Step int `json:"step"`
}

// StockStepper returns the form field of field, a stock count, whose
// control the StockStepper component draws.
func StockStepper(field *int, props StockStepperProps) *form.CustomField {
	return form.NewCustomField(field, "StockStepper").Props(props)
}

//#endregion extending/custom-components/2
