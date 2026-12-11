package seeders

import (
	"context"
	"math"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"shop/models"
)

// buyers are the customers, oldest first: a name and the country their
// orders ship to.
var buyers = []struct {
	name    string
	country string
}{
	{"Mia Mitchell", "Australia"},
	{"Ethan Carter", "United States"},
	{"Poppy Turner", "United Kingdom"},
	{"Oliver Shaw", "United Kingdom"},
	{"Isabela Souza", "Brazil"},
	{"Sofia Russo", "Italy"},
	{"Aarav Gupta", "India"},
	{"Álvaro García", "Spain"},
	{"Hugo Fontaine", "France"},
	{"Lena Fischer", "Germany"},
	{"Noah Williams", "Canada"},
	{"Yuki Tanaka", "Japan"},
	{"Chloé Martin", "France"},
	{"Lucas Silva", "Brazil"},
	{"Emma Johansson", "Sweden"},
	{"Liam O'Brien", "Ireland"},
	{"Mei Lin", "Singapore"},
	{"Jonas Becker", "Germany"},
	{"Ava Thompson", "United States"},
	{"Mateo López", "Mexico"},
	{"Freya Nielsen", "Denmark"},
	{"Ravi Patel", "India"},
	{"Grace Kim", "South Korea"},
	{"Daniel Novak", "Czechia"},
	{"Amelia Brown", "Australia"},
	{"Lars Berg", "Norway"},
	{"Zoe Anderson", "Canada"},
	{"Marco Bianchi", "Italy"},
	{"Hana Sato", "Japan"},
	{"Jack Wilson", "New Zealand"},
	{"Elena Popescu", "Romania"},
	{"Sebastian Wagner", "Austria"},
	{"Nora Hansen", "Norway"},
	{"Diego Fernández", "Argentina"},
	{"Charlotte Davies", "United Kingdom"},
	{"Minh Nguyen", "Vietnam"},
	{"Anna Kowalska", "Poland"},
	{"James Miller", "United States"},
	{"Sara Lindqvist", "Sweden"},
	{"Tomás Costa", "Portugal"},
	{"Layla Hassan", "United Arab Emirates"},
	{"Finn de Vries", "Netherlands"},
	{"Ruby Clarke", "Australia"},
	{"Kenji Watanabe", "Japan"},
	{"Isla Murray", "United Kingdom"},
	{"Matteo Romano", "Italy"},
	{"Priya Sharma", "India"},
	{"Leo Dubois", "Belgium"},
	{"Harper Moore", "United States"},
	{"Aisha Okafor", "Nigeria"},
	{"Felix Weber", "Switzerland"},
	{"Valentina Rossi", "Italy"},
	{"Samuel Cohen", "Israel"},
	{"Ingrid Larsen", "Denmark"},
	{"Arjun Mehta", "India"},
	{"Clara Schmidt", "Germany"},
	{"Benjamin Lee", "Canada"},
	{"Lucía Martínez", "Spain"},
	{"Theo Walker", "United Kingdom"},
	{"Maya Rosen", "United States"},
}

const (
	// orderCount is how many orders the seed places, over the last six
	// months.
	orderCount = 320
	// orderDays and customerDays are how many days back the first order and
	// the first customer go.
	orderDays    = 180.0
	customerDays = 400.0
	// minutesPerDay is how many minutes a day holds.
	minutesPerDay = 24 * 60
)

// line is a line of an order the seed places: a product and how many of it.
type line struct {
	product  models.Product
	quantity int32
}

// sales seeds the customers and their orders. Both grow over time, more of
// them each week than the week before, so the dashboard's figures rise
// against the month before. An order's status follows its age: the last two
// days' are pending, the two before processing, the rest of the week's
// shipped and older ones delivered, with one in seventeen cancelled.
func sales(ctx context.Context) error {
	now := date.Now(ctx)
	ago := func(minutes int64) time.Time { return now.Add(-time.Duration(minutes) * time.Minute) }

	joining := make([]models.Customer, 0, len(buyers))
	for index, buyer := range buyers {
		joined := ago(minutesAgo(index, len(buyers), customerDays))
		joining = append(joining, models.Customer{
			Name:      buyer.name,
			Email:     email(buyer.name),
			Country:   buyer.country,
			CreatedAt: joined,
			UpdatedAt: joined,
		})
	}
	if err := model.InsertMany(ctx, joining); err != nil {
		return err
	}
	customers, err := model.Query[models.Customer]().OrderBy("id").Get(ctx)
	if err != nil {
		return err
	}
	products, err := model.Query[models.Product]().Where("status", "!=", string(models.ProductStatusDraft)).OrderBy("id").Get(ctx)
	if err != nil {
		return err
	}

	orders := make([]models.Order, 0, orderCount)
	lines := make([][]line, 0, orderCount)
	for index := range orderCount {
		minutes := minutesAgo(index, orderCount, orderDays)
		placed := ago(minutes)
		status := statusOf(index, minutes/minutesPerDay)
		// Each order's customer had joined before it, so the older orders go
		// to the older customers.
		joined := 0
		for _, customer := range customers {
			if customer.CreatedAt.Before(placed) {
				joined++
			}
		}
		customer := customers[(index*37+11)%max(joined, 1)]
		items := orderLines(index, products)
		total := numeric.FromInt(0)
		for _, item := range items {
			total = total.Add(item.product.Price.Mul(numeric.FromInt(int64(item.quantity))))
		}
		order := models.Order{
			CustomerID:      customer.ID,
			Number:          strconv.Itoa(10_001 + index),
			Status:          status,
			Total:           total,
			ShippingCountry: customer.Country,
			PlacedAt:        placed,
			CreatedAt:       placed,
			UpdatedAt:       placed,
		}
		if status == models.OrderStatusShipped || status == models.OrderStatusDelivered {
			order.ShippedAt = new(placed.Add(26 * time.Hour))
		}
		orders = append(orders, order)
		lines = append(lines, items)
	}
	if err := model.InsertMany(ctx, orders); err != nil {
		return err
	}

	placedOrders, err := model.Query[models.Order]().OrderBy("id").Get(ctx)
	if err != nil {
		return err
	}
	var items []models.OrderItem
	for index, order := range placedOrders {
		for _, item := range lines[index] {
			items = append(items, models.OrderItem{
				OrderID:   order.ID,
				ProductID: item.product.ID,
				Quantity:  item.quantity,
				UnitPrice: item.product.Price,
				CreatedAt: orders[index].PlacedAt,
				UpdatedAt: orders[index].PlacedAt,
			})
		}
	}

	return model.InsertMany(ctx, items)
}

// minutesAgo returns how many minutes before the seed the index-th of count
// records falls, spread over span days, in order, with more of them in each
// day than in the one before.
func minutesAgo(index, count int, span float64) int64 {
	share := (float64(index) + 0.5) / float64(count)

	return int64(span * (1 - math.Sqrt(share)) * minutesPerDay)
}

func statusOf(index int, days int64) models.OrderStatus {
	switch {
	case index%17 == 5:
		return models.OrderStatusCancelled
	case days <= 1:
		return models.OrderStatusPending
	case days <= 3:
		return models.OrderStatusProcessing
	case days <= 7:
		return models.OrderStatusShipped
	default:
		return models.OrderStatusDelivered
	}
}

// orderLines returns one to three of the products, each once or twice.
func orderLines(index int, products []models.Product) []line {
	count := 1
	if index%3 == 0 {
		count++
	}
	if index%7 == 0 {
		count++
	}
	lines := make([]line, 0, count)
	for position := range count {
		quantity := int32(1)
		if (index+position)%5 == 0 {
			quantity = 2
		}
		lines = append(lines, line{product: products[(index*7+position*5)%len(products)], quantity: quantity})
	}

	return lines
}

// email returns the customer's address, from their name, as
// mia.mitchell@example.com.
func email(name string) string {
	return strings.ReplaceAll(slug(name), "-", ".") + "@example.com"
}
