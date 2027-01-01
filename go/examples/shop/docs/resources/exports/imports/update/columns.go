package admin

import (
	"strings"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/imports"

	"shop/models"
)

//#region resources/importing/relationship

func productsImport(p *models.Product) *imports.Importer {
	return imports.New(
		imports.NewColumn(&p.Name).RequiredMapping(),
		imports.NewColumn(&p.Category.Name).Label("Category").Fallback("Uncategorized"),
		imports.NewBelongsToManyColumn(&p.Tags, func(t *models.Tag) *string { return &t.Name }),
	)
}

//#endregion resources/importing/relationship

func canadiansImport(c *models.Customer) *imports.Importer {
	//#region resources/importing/fill
	return imports.New(
		imports.NewColumn(&c.Name).RequiredMapping(),
		imports.NewColumn(&c.Email).RequiredMapping(),
	).
		ResolveRecord(&c.Email).
		FillOnCreate(&c.Country, "Canada")
	//#endregion resources/importing/fill
}

//#region resources/importing/cast-options

// PriceImportOptions is what the team says of a supplier's file.
type PriceImportOptions struct {
	// DecimalComma is whether the file writes 1.299,50 for 1,299.50.
	DecimalComma bool `json:"decimal_comma"`
}

func pricesImport(p *models.Product) *imports.Importer {
	return imports.New(
		imports.NewColumn(&p.SKU).RequiredMapping(),
		imports.NewColumn(&p.Price).CastOptionsFunc(func(cell string, options PriceImportOptions) string {
			if options.DecimalComma {
				return strings.ReplaceAll(strings.ReplaceAll(cell, ".", ""), ",", ".")
			}

			return strings.ReplaceAll(cell, ",", "")
		}),
	).
		ResolveRecord(&p.SKU).
		Options(func(in *PriceImportOptions) []form.Component {
			return []form.Component{form.NewToggle(&in.DecimalComma)}
		})
}

//#endregion resources/importing/cast-options

func boundedImport(c *models.Customer) *imports.Importer {
	//#region resources/importing/limits
	return imports.New(imports.NewColumn(&c.Email).RequiredMapping()).
		MaxBytes(5 * 1024 * 1024).
		MaxRows(2_000).
		ChunkSize(50).
		FileDisk("imports")
	//#endregion resources/importing/limits
}

func polishImport(c *models.Customer) *imports.Importer {
	//#region resources/importing/encoding
	return imports.New(
		imports.NewColumn(&c.Name).RequiredMapping(),
		imports.NewColumn(&c.Email).RequiredMapping(),
	).
		CSVEncoding("windows-1250")
	//#endregion resources/importing/encoding
}
