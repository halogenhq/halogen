// Package calling contains the examples for docs/plugins/build-a-plugin.md.
package calling

//#region extending/build-a-plugin/typed-address
import (
	"context"

	"go.laravel.com/httpclient"

	"halogenhq.dev/halogen/publicnetwork"
)

var transport = publicnetwork.Transport()

// Notify tells the address in the settings that a product runs low.
func Notify(ctx context.Context, url, sku string) error {
	if err := publicnetwork.Check(url); err != nil {
		return err
	}
	response, err := httpclient.Transport(transport).
		CheckRedirect(publicnetwork.NoRedirect).
		JSON(map[string]string{"low_stock": sku}).
		Post(ctx, url)
	if err != nil {
		return err
	}

	return response.EnsureSuccessful()
}

//#endregion extending/build-a-plugin/typed-address
