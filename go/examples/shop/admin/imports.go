package admin

import (
	"halogenhq.dev/halogen/imports"

	"shop/models"
)

// customersImport reads a sheet of customers, such as a trade fair's
// sign-ups: a row updates the customer of its email address and adds the
// others. A blank phone keeps the one on file, and the failed rows' file
// leaves the phone numbers out.
func customersImport(c *models.Customer) *imports.Importer {
	return imports.New(
		imports.NewColumn(&c.Name).RequiredMapping(),
		imports.NewColumn(&c.Email).RequiredMapping().Guess("E-mail", "Email address"),
		imports.NewColumn(&c.Phone).Sensitive().IgnoreBlankState(),
		imports.NewColumn(&c.Country).RequiredMapping(),
	).ResolveRecord(&c.Email)
}
