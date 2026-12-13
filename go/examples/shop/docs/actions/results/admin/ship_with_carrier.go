package admin

//#region actions/results/4
import "halogenhq.dev/halogen/action"

// labelRefused reports a shipment whose card was charged but whose label
// the carrier didn't print.
func labelRefused() *action.Result {
	return action.Partial(
		[]*action.Step{action.NewStep("Charged the card")},
		[]*action.Step{action.NewStep("Printed the shipping label").Reason("The carrier's service is down")},
	)
}

//#endregion actions/results/4
