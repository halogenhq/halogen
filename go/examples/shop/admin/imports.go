package admin

//#region resources/exports/imports-1
import (
	"halogenhq.dev/halogen/imports"

	"shop/models"
)

// A blank phone keeps the one on file, and the failed rows' file leaves the phone numbers out.
func customersImport(c *models.Customer) *imports.Importer {
	return imports.New(
		imports.NewColumn(&c.Name).RequiredMapping().Example("Olivia Martin"),
		imports.NewColumn(&c.Email).RequiredMapping().Guess("E-mail", "Email address").Example("olivia@example.com"),
		imports.NewColumn(&c.Phone).Sensitive().IgnoreBlankState(),
		imports.NewColumn(&c.Country).RequiredMapping().Example("Canada"),
	).ResolveRecord(&c.Email)
}

//#endregion resources/exports/imports-1
