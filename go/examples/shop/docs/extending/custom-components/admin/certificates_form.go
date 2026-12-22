package admin

//#region extending/custom-components/related-upload-field
import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// CertificatesForm takes PDF files of up to 5 MB.
func CertificatesForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		form.NewRelatedCustomField[models.Product](&p.Certificates, "CertificatesInput", Certificates{}).
			Uploads(form.NewFileRules().
				AcceptedFileTypes("application/pdf").
				MaxSize(5_120)),
	)
}

//#endregion extending/custom-components/related-upload-field
