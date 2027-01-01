package models

import (
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"
)

// Newsletter is an email that the shop sends to the customers who asked for
// it.
type Newsletter string

// The newsletters.
const (
	// NewsletterNewArrivals is the products added to the catalog each week.
	NewsletterNewArrivals Newsletter = "new_arrivals"
	// NewsletterOffers is the sales and coupons.
	NewsletterOffers Newsletter = "offers"
	// NewsletterBackInStock is a product the customer looked at, in stock
	// again.
	NewsletterBackInStock Newsletter = "back_in_stock"
)

// Newsletters are the newsletters, in the order the panel offers them.
var Newsletters = []Newsletter{NewsletterNewArrivals, NewsletterOffers, NewsletterBackInStock}

// Label returns the newsletter as the panel shows it.
func (n Newsletter) Label() string {
	switch n {
	case NewsletterOffers:
		return "Offers"
	case NewsletterBackInStock:
		return "Back in stock"
	default:
		return "New arrivals"
	}
}

//#region resources/enums/descriptions

// NewsletterDescriptions returns what each newsletter sends, by its value,
// as a choice's descriptions take them.
func NewsletterDescriptions() map[string]string {
	return map[string]string{
		string(NewsletterNewArrivals): "The products added to the catalog each week.",
		string(NewsletterOffers):      "Sales and coupons, a few times a month.",
		string(NewsletterBackInStock): "A product the customer looked at is in stock again.",
	}
}

//#endregion resources/enums/descriptions

//#region infolists/repeatable-entry/3
//#region forms/repeater/2

// Address is an address that a customer ships to, one of the list on their
// record.
type Address struct {
	// Label is what the customer calls it, such as "Home" or "Office".
	Label      string  `json:"label"`
	Street     string  `json:"street"`
	City       string  `json:"city"`
	PostalCode *string `json:"postal_code"`
	Country    string  `json:"country"`
	// Primary is where an order ships unless the customer picks another.
	Primary bool `json:"primary"`
}

//#endregion forms/repeater/2
//#endregion infolists/repeatable-entry/3

// ContactChannel is a way the shop may contact a customer about their
// orders, which the customer agreed to.
type ContactChannel string

// The contact channels.
const (
	ContactChannelEmail ContactChannel = "email"
	ContactChannelSMS   ContactChannel = "sms"
	ContactChannelPhone ContactChannel = "phone"
)

// ContactChannels are the contact channels, in the order the panel offers
// them.
var ContactChannels = []ContactChannel{ContactChannelEmail, ContactChannelSMS, ContactChannelPhone}

//#region resources/enums/labels

// Label returns the channel as the panel shows it.
func (c ContactChannel) Label() string {
	switch c {
	case ContactChannelSMS:
		return "SMS"
	case ContactChannelPhone:
		return "Phone"
	default:
		return "Email"
	}
}

//#endregion resources/enums/labels

// Icon returns the icon the panel shows for the channel.
func (c ContactChannel) Icon() schema.Icon {
	switch c {
	case ContactChannelSMS:
		return schema.IconMessageSquare
	case ContactChannelPhone:
		return schema.IconPhone
	default:
		return schema.IconMail
	}
}

// Customer is someone who buys from the shop. A new customer takes no
// discount, the column's default, unless the form sets one.
type Customer struct {
	model.Model

	ID      int64   `json:"id"`
	Name    string  `json:"name"`
	Email   string  `json:"email"`
	Phone   *string `json:"phone"`
	Country string  `json:"country"`
	// Region is the state, province or territory, for the countries whose
	// addresses name one.
	Region    *string   `json:"region"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
	// DeletedAt is when an admin deleted the customer, who stays in the
	// trash, with their orders, until restored.
	DeletedAt *time.Time `json:"deleted_at"`
	// Birthday is the day the shop sends the customer a birthday coupon.
	Birthday *date.Date `json:"birthday"`
	// Newsletters are the emails the customer asked for.
	Newsletters *db.JSON[[]Newsletter] `json:"newsletters"`
	// Discount is the percentage off every order, for a loyal customer.
	Discount int `json:"discount" db:",default"`
	// Tags are the team's labels for the customer, such as "wholesale".
	Tags *db.JSON[[]string] `json:"tags"`
	// Addresses are the addresses the customer ships to.
	Addresses *db.JSON[[]Address] `json:"addresses"`
	// ContactChannels are how the customer agreed to be contacted about
	// their orders.
	ContactChannels *db.JSON[[]ContactChannel] `json:"contact_channels"`

	//#region getting-started/tutorial-orders/4
	Orders []Order `json:"orders,omitzero" model:"has_many"`
	// OrdersCount is how many orders the customer has placed, which the list
	// loads.
	OrdersCount *int64 `json:"orders_count,omitzero" model:"count"`
	//#endregion getting-started/tutorial-orders/4
	// OrdersSumTotal is what the customer has spent over every order, and
	// OrdersAvgTotal what they spend on an order.
	OrdersSumTotal *float64 `json:"orders_sum_total,omitzero" model:"sum=orders.total"`
	OrdersAvgTotal *float64 `json:"orders_avg_total,omitzero" model:"avg=orders.total"`
	// OrdersMinPlacedAt is when the customer placed their first order, and
	// OrdersMaxPlacedAt their last.
	OrdersMinPlacedAt *time.Time `json:"orders_min_placed_at,omitzero" model:"min=orders.placed_at"`
	OrdersMaxPlacedAt *time.Time `json:"orders_max_placed_at,omitzero" model:"max=orders.placed_at"`
	// OrdersExists is whether the customer has placed an order at all.
	OrdersExists *bool `json:"orders_exists,omitzero" model:"exists=orders"`
	//#region tables/relationship-columns/open-orders
	// OpenOrders are the orders that still wait to leave the warehouse, and
	// OpenOrdersCount is how many there are.
	OpenOrders      []Order `json:"open_orders,omitzero" model:"has_many,scope=Open"`
	OpenOrdersCount *int64  `json:"open_orders_count,omitzero" model:"count"`
	//#endregion tables/relationship-columns/open-orders
	// Items are what the customer bought: the items of their orders.
	Items []OrderItem `json:"items,omitzero" model:"has_many_through,through=orders.items"`
}
