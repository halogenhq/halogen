package admin

import (
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

//#region forms/text-input/5

// SupplierInput is a supplier's details, as an action's modal takes them.
type SupplierInput struct {
	Website *string `json:"website"`
}

// SupplierFields take the supplier's website.
func SupplierFields(in *SupplierInput) []form.Component {
	return []form.Component{form.NewTextInput(&in.Website).URL().MaxLength(255)}
}

//#endregion forms/text-input/5

//#region forms/text-input/6

// TeamMember holds the password for a staff account.
type TeamMember struct {
	Password string `json:"password"`
}

// TeamMemberFields take the member's password, which they may show as
// they type it.
func TeamMemberFields(in *TeamMember) []form.Component {
	return []form.Component{
		form.NewTextInput(&in.Password).
			Password().
			Revealable().
			RequiredOn(schema.OperationCreate).
			MinLength(12),
	}
}

//#endregion forms/text-input/6

//#region forms/text-input/7

// RevealableFields take the member's password, with a button that shows
// it as they type it.
func RevealableFields(in *TeamMember) []form.Component {
	return []form.Component{form.NewTextInput(&in.Password).Password().Revealable()}
}

//#endregion forms/text-input/7

//#region forms/text-input/8

// Account is what a user confirms before a change to their account.
type Account struct {
	CurrentPassword string `json:"current_password"`
}

// AccountFields check the password that the user types against their own.
func AccountFields(in *Account) []form.Component {
	return []form.Component{form.NewTextInput(&in.CurrentPassword).Password().CurrentPassword().Required()}
}

//#endregion forms/text-input/8

//#region forms/text-input/payment-gateway-key

// GatewaySettings is the payment gateway's settings, whose key no page
// shows back.
type GatewaySettings struct {
	PaymentGatewayKey *form.Secret `json:"payment_gateway_key"`
}

// GatewayFields take the gateway's key, which its type masks.
func GatewayFields(in *GatewaySettings) []form.Component {
	return []form.Component{
		form.NewTextInput(&in.PaymentGatewayKey).
			Label("Payment gateway key").
			HelperText("Leave it blank to keep the current key."),
	}
}

//#endregion forms/text-input/payment-gateway-key

//#region forms/text-input/9

// ShippingInput is a parcel's weight, kept as the text the user typed.
type ShippingInput struct {
	WeightKg string `json:"weight_kg"`
}

// ShippingFields take the weight as numeric text.
func ShippingFields(in *ShippingInput) []form.Component {
	return []form.Component{form.NewTextInput(&in.WeightKg).Numeric()}
}

//#endregion forms/text-input/9

//#region forms/text-input/10

// AddressInput is a postal address, whose code keeps its leading zeros.
type AddressInput struct {
	PostalCode string `json:"postal_code"`
}

// AddressFields take a postal code of five digits.
func AddressFields(in *AddressInput) []form.Component {
	return []form.Component{form.NewTextInput(&in.PostalCode).Integer().MinLength(5).MaxLength(5)}
}

//#endregion forms/text-input/10

//#region forms/text-input/15

// SaleInput is a product's regular price and its price on sale.
type SaleInput struct {
	RegularPrice numeric.Decimal `json:"regular_price"`
	SalePrice    numeric.Decimal `json:"sale_price"`
}

// RegularPriceFields take a regular price above the sale price.
func RegularPriceFields(in *SaleInput) []form.Component {
	return []form.Component{
		form.NewTextInput(&in.SalePrice),
		form.NewTextInput(&in.RegularPrice).GT(&in.SalePrice),
	}
}

//#endregion forms/text-input/15

//#region forms/text-input/16

// SalePriceFields take a sale price below the regular price.
func SalePriceFields(in *SaleInput) []form.Component {
	return []form.Component{
		form.NewTextInput(&in.RegularPrice),
		form.NewTextInput(&in.SalePrice).LT(&in.RegularPrice),
	}
}

//#endregion forms/text-input/16

//#region forms/text-input/30

// GiftInput is the engraving a gift order carries.
type GiftInput struct {
	Engraving string `json:"engraving"`
}

// GiftFields keep the engraving's spaces as the customer typed them.
func GiftFields(in *GiftInput) []form.Component {
	return []form.Component{form.NewTextInput(&in.Engraving).WithoutTrim()}
}

//#endregion forms/text-input/30

//#region forms/text-input/33

// ListingInput is a marketplace listing.
type ListingInput struct {
	Name  string `json:"name"`
	Brand string `json:"brand"`
	Title string `json:"title"`
}

// ListingFields fill the listing's title from its brand and its name.
func ListingFields(in *ListingInput) []form.Component {
	return []form.Component{
		form.NewTextInput(&in.Brand),
		form.NewTextInput(&in.Name),
		form.NewTextInput(&in.Title).DeriveFromTemplate("{} {}", &in.Brand, &in.Name),
	}
}

//#endregion forms/text-input/33

func PriceRange(in *SaleInput) []form.Component {
	return []form.Component{
		//#region forms/text-input/inclusive
		form.NewTextInput(&in.RegularPrice).GTE(&in.SalePrice),
		form.NewTextInput(&in.SalePrice).LTE(&in.RegularPrice),
		//#endregion forms/text-input/inclusive
	}
}

//#region forms/text-input/secret

func configureGateway(value string, configure func(string)) {
	key := form.NewSecret(value)
	if !key.IsZero() {
		configure(key.Expose())
	}
}

//#endregion forms/text-input/secret

//#region forms/text-input/merge-tags

// CustomerTags are what the shop fills in for each customer a newsletter goes
// to.
var CustomerTags = []form.SelectOption{
	form.Option("first_name", "First name"),
	form.Option("country", "Country"),
}

// Newsletter is an email to the shop's customers, written in the panel.
type Newsletter struct {
	Subject string `json:"subject"`
}

// NewsletterFields ask for the newsletter's subject.
func NewsletterFields(n *Newsletter) []form.Component {
	return []form.Component{form.NewTextInput(&n.Subject).Required().MergeTags(CustomerTags...)}
}

//#endregion forms/text-input/merge-tags
