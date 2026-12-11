package seeders

import (
	"context"
	"math"
	"strings"
	"time"

	"go.laravel.com/model"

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

// customerDays is how many days back the first customer goes.
const customerDays = 400.0

// sales seeds the customers, more of them each week than the week before,
// as Rust Shop's seed does.
func sales(ctx context.Context) error {
	now := time.Now()
	for index, buyer := range buyers {
		joined := now.Add(-time.Duration(minutesAgo(index, len(buyers), customerDays)) * time.Minute)
		customer := models.Customer{
			Name:      buyer.name,
			Email:     strings.ReplaceAll(slug(buyer.name), "-", ".") + "@example.com",
			Country:   buyer.country,
			CreatedAt: joined,
			UpdatedAt: joined,
		}
		if err := model.Create(ctx, &customer); err != nil {
			return err
		}
	}

	return nil
}

// minutesAgo returns how many minutes before the seed the index-th of count
// records falls, spread over span days, in order, with more of them in each
// day than in the one before.
func minutesAgo(index, count int, span float64) int64 {
	share := (float64(index) + 0.5) / float64(count)

	return int64(span * (1 - math.Sqrt(share)) * 24 * 60)
}
