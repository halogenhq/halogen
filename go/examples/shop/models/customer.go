package models

import (
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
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

// NewsletterDescriptions returns what each newsletter sends, by its value,
// as a choice's descriptions take them.
func NewsletterDescriptions() map[string]string {
	return map[string]string{
		string(NewsletterNewArrivals): "The products added to the catalog each week.",
		string(NewsletterOffers):      "Sales and coupons, a few times a month.",
		string(NewsletterBackInStock): "A product the customer looked at is in stock again.",
	}
}

// Customer is someone who buys from the shop. A new customer takes no
// discount, the column's default, unless the form sets one.
type Customer struct {
	ID        int64     `json:"id"`
	Name      string    `json:"name"`
	Email     string    `json:"email"`
	Phone     *string   `json:"phone"`
	Country   string    `json:"country"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
	// Birthday is the day the shop sends the customer a birthday coupon.
	Birthday *date.Date `json:"birthday"`
	// Newsletters are the emails the customer asked for.
	Newsletters *db.JSON[[]Newsletter] `json:"newsletters"`
	// Discount is the percentage off every order, for a loyal customer.
	Discount int `json:"discount" db:",default"`
	// Tags are the team's labels for the customer, such as "wholesale".
	Tags *db.JSON[[]string] `json:"tags"`

	Orders []Order `json:"orders,omitzero" model:"has_many"`
	// OrdersCount is how many orders the customer has placed, which the list
	// loads.
	OrdersCount *int64 `json:"orders_count,omitzero" model:"count"`
	// OrdersSumTotal is what the customer has spent over every order, and
	// OrdersAvgTotal what they spend on an order.
	OrdersSumTotal *float64 `json:"orders_sum_total,omitzero" model:"sum=orders.total"`
	OrdersAvgTotal *float64 `json:"orders_avg_total,omitzero" model:"avg=orders.total"`
}
