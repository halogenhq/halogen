package seeders

import (
	"context"
	"strings"

	"go.laravel.com/model"
	"go.laravel.com/numeric"
	"go.laravel.com/str"

	"shop/models"
)

// shelves are the catalog's categories, each with its parent's slug: the
// top-level ones first.
var shelves = []struct {
	name   string
	parent string
}{
	{"Audio", ""},
	{"Kitchen", ""},
	{"Workspace", ""},
	{"Bags", ""},
	{"Headphones", "audio"},
	{"Speakers", "audio"},
	{"Coffee", "kitchen"},
	{"Cookware", "kitchen"},
}

// item is a product of the catalog, as its store page shows it.
type item struct {
	name     string
	category string
	sku      string
	price    string
	stock    int
	status   models.ProductStatus
	featured bool
	// pitch is the opening line of the product's description.
	pitch string
}

var items = []item{
	{"Aria Wireless Headphones", "headphones", "AUD-1001", "249.00", 25, models.ProductStatusActive, true, "Adaptive noise cancelling and 40 hours of battery in a frame that weighs 250 grams."},
	{"Pulse Sport Earbuds", "headphones", "AUD-1002", "129.00", 64, models.ProductStatusActive, false, "Sweat-proof earbuds with ear hooks that stay put on a long run."},
	{"Studio Monitor Headphones", "headphones", "AUD-1003", "189.00", 8, models.ProductStatusActive, false, "A flat, honest sound for mixing, with a coiled cable you can replace."},
	{"Echo Bookshelf Speakers", "speakers", "AUD-2001", "349.00", 12, models.ProductStatusActive, true, "A pair of walnut speakers that fill a living room without a subwoofer."},
	{"Drift Portable Speaker", "speakers", "AUD-2002", "89.00", 40, models.ProductStatusActive, false, "Waterproof, floats, and plays for a whole day at the beach."},
	{"Halo Smart Speaker", "speakers", "AUD-2003", "119.00", 0, models.ProductStatusArchived, false, "Room-filling sound with a light ring that shows what it hears."},
	{"Pour-Over Coffee Set", "coffee", "KIT-1001", "59.00", 52, models.ProductStatusActive, true, "A glass dripper, a carafe and a gooseneck kettle for a slow morning cup."},
	{"Burr Coffee Grinder", "coffee", "KIT-1002", "149.00", 17, models.ProductStatusActive, false, "Forty grind settings, from espresso to cold brew, with steel conical burrs."},
	{"Ceramic Travel Mug", "coffee", "KIT-1003", "24.00", 120, models.ProductStatusActive, false, "A double-walled ceramic mug that keeps coffee hot for an hour."},
	{"Cast Iron Skillet", "cookware", "KIT-2001", "45.00", 33, models.ProductStatusActive, false, "Seasoned and ready to cook on, on any stove or over a campfire."},
	{"Chef's Knife", "cookware", "KIT-2002", "98.00", 21, models.ProductStatusActive, false, "A 20 cm blade of hardened steel, balanced for long evenings of prep."},
	{"Linen Apron", "cookware", "KIT-2003", "32.00", 0, models.ProductStatusDraft, false, "Washed linen with deep pockets and straps that cross at the back."},
	{"Aluminum Laptop Stand", "workspace", "WRK-1001", "69.00", 45, models.ProductStatusActive, false, "Lifts a laptop to eye level and folds flat into a bag."},
	{"Mechanical Keyboard", "workspace", "WRK-1002", "159.00", 14, models.ProductStatusActive, true, "A compact board with hot-swappable switches and a solid aluminum case."},
	{"Felt Desk Mat", "workspace", "WRK-1003", "29.00", 80, models.ProductStatusActive, false, "Merino wool felt that softens the desk and quiets the keyboard."},
	{"Canvas Weekender Bag", "bags", "BAG-1001", "139.00", 19, models.ProductStatusActive, false, "Waxed canvas and leather handles, sized for a carry-on."},
	{"Roll-Top Backpack", "bags", "BAG-1002", "119.00", 27, models.ProductStatusActive, false, "Waterproof, with a padded sleeve for a 16-inch laptop."},
	{"Leather Card Wallet", "bags", "BAG-1003", "49.00", 0, models.ProductStatusDraft, false, "Six cards and a few folded notes in vegetable-tanned leather."},
}

// catalog seeds eight shelves, two levels deep, and eighteen products on
// them.
func catalog(ctx context.Context) error {
	for _, shelf := range shelves {
		category := models.Category{Name: shelf.name, Slug: slug(shelf.name)}
		if shelf.parent != "" {
			parent, err := categoryOf(ctx, shelf.parent)
			if err != nil {
				return err
			}
			category.ParentID = &parent.ID
		}
		if err := model.Create(ctx, &category); err != nil {
			return err
		}
	}

	for _, item := range items {
		category, err := categoryOf(ctx, item.category)
		if err != nil {
			return err
		}
		price, err := numeric.Parse(item.price)
		if err != nil {
			return err
		}
		product := models.Product{
			CategoryID:  category.ID,
			Name:        item.name,
			Slug:        slug(item.name),
			SKU:         item.sku,
			Description: new(description(item.pitch)),
			Price:       price,
			Stock:       item.stock,
			Status:      item.status,
			Featured:    item.featured,
		}
		if err := model.Create(ctx, &product); err != nil {
			return err
		}
	}

	return nil
}

func categoryOf(ctx context.Context, slug string) (models.Category, error) {
	return model.Query[models.Category]().WhereEq("slug", slug).First(ctx)
}

// slug returns the slug of name as Laravel's Str::slug writes it, which
// drops an apostrophe where str.Slug splits a word at it: "Chef's Knife" is
// chefs-knife, as in Rust Shop.
func slug(name string) string {
	return str.Slug(strings.NewReplacer("'", "", "’", "").Replace(name))
}

// description is the store page's description, as the rich editor writes its
// HTML.
func description(pitch string) string {
	return "<p>" + pitch + "</p><h2>Why you'll love it</h2><ul><li><p>Designed in-house and tested for a year of daily " +
		"use</p></li><li><p>Free shipping on orders over $75</p></li><li><p>Two-year warranty and 30-day " +
		"returns</p></li></ul>"
}
