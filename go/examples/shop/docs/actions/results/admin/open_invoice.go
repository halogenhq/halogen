package admin

//#region actions/results/open-file
import (
	"context"
	"io"

	"go.laravel.com/storage"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OpenInvoice shows the order's invoice, which the accounts keep as a PDF.
type OpenInvoice struct{}

func (OpenInvoice) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Invoice").Icon(schema.IconFileText).Openable()
}

func (OpenInvoice) Authorize(context.Context, *models.User, *models.Order) error {
	return nil
}

func (OpenInvoice) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	disk, path := storage.Use("local"), "invoices/"+order.Number+".pdf"
	if missing, err := disk.Missing(ctx, path); err != nil {
		return nil, err
	} else if missing {
		return action.Danger("This order has no invoice yet."), nil
	}
	invoice, err := disk.Get(ctx, path)
	if err != nil {
		return nil, err
	}

	return action.Download("invoice-"+order.Number+".pdf", func(w io.Writer) error {
		_, err := w.Write(invoice)
		return err
	}), nil
}

//#endregion actions/results/open-file
