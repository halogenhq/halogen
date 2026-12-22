package tests

//#region test-and-deploy/test-extensions/4
import (
	"os"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
)

func TestTheStockStepperReceivesWhatItsSchemaDescribes(t *testing.T) {
	schema, err := os.ReadFile("../../../../resources/js/halogen/stock-stepper.schema.json")
	if err != nil {
		t.Fatal(err)
	}
	client := start(t)
	admin := client.Create(factories.User)

	page := client.ActingAs(&admin).Get("/admin/products/aria-wireless-headphones/edit").AssertOK()
	halogentest.AssertCustomProps(t, "StockStepper", schema, page.Prop[any]("resource"), page.Prop[any]("panel"))
}

//#endregion test-and-deploy/test-extensions/4
