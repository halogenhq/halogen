// Package admin holds the shipping rates for "Build a table over another data source".
package admin

//#region tables/custom-data/1
import "go.laravel.com/numeric"

// ShippingRate quotes one carrier service for a parcel.
type ShippingRate struct {
	Service string          `json:"service"`
	Price   numeric.Decimal `json:"price"`
	Days    int             `json:"days"`
}

//#endregion tables/custom-data/1
