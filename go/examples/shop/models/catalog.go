package models

import (
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
)

//#region forms/repeater/builder-2

// BannerBlock is a wide picture with a heading, which opens a category's
// page.
type BannerBlock struct {
	Heading    string  `json:"heading"`
	Subheading *string `json:"subheading"`
	// Image is the path of the banner's picture on the public disk.
	Image *string `json:"image"`
}

// TextBlock is a passage of text on a category's page, in Markdown.
type TextBlock struct {
	Content string `json:"content"`
}

// ProductBlock is one of the catalog's products, shown as a card on a
// category's page.
type ProductBlock struct {
	ProductID int64    `json:"product_id"`
	Product   *Product `json:"product,omitzero" model:"belongs_to"`
	// Note is a line above the card, such as "Our pick for the gym".
	Note *string `json:"note"`
}

// PageBlock is one of the blocks a category's page on the store is built
// from, in order, which its type names and its data holds.
type PageBlock struct {
	Type string `json:"type"`
	Data any    `json:"data"`
}

// The types of a category page's blocks.
const (
	PageBlockBanner  = "banner"
	PageBlockText    = "text"
	PageBlockProduct = "product"
)

//#endregion forms/repeater/builder-2

// Category is a shelf of the catalog, under another one or at its top.
type Category struct {
	model.Model

	ID        int64     `json:"id"`
	ParentID  *int64    `json:"parent_id"`
	Name      string    `json:"name"`
	Slug      string    `json:"slug"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	// Color is the shelf's accent on the store's pages, as a CSS color.
	Color *string `json:"color"`
	// Icon is the shelf's icon in the store's menu, by its name.
	Icon *string `json:"icon"`
	// Image is the path of the shelf's banner on the public disk.
	Image *string `json:"image"`
	// Page is the category's page on the store, block by block.
	Page *db.JSON[[]PageBlock] `json:"page"`

	Position int32 `json:"position" db:",default"`

	Parent        *Category `json:"parent,omitzero" model:"belongs_to,foreign_key=parent_id"`
	Products      []Product `json:"products,omitzero" model:"has_many"`
	ProductsCount *int64    `json:"products_count,omitzero" model:"count"`
}

// ProductStatus is whether a product is on sale.
type ProductStatus string

// The statuses of a product.
const (
	// ProductStatusDraft is a product still being written up, which the
	// store doesn't show.
	ProductStatusDraft ProductStatus = "draft"
	// ProductStatusActive is a product on sale.
	ProductStatusActive ProductStatus = "active"
	// ProductStatusArchived is a product no longer sold, kept for the orders
	// that hold it.
	ProductStatusArchived ProductStatus = "archived"
)

// ProductStatuses are the statuses of a product, in the order the panel
// lists them.
var ProductStatuses = []ProductStatus{ProductStatusDraft, ProductStatusActive, ProductStatusArchived}

// Label returns the status as the panel shows it.
func (s ProductStatus) Label() string {
	switch s {
	case ProductStatusActive:
		return "Active"
	case ProductStatusArchived:
		return "Archived"
	default:
		return "Draft"
	}
}

// Color returns the color the panel shows the status in: gray for a draft,
// success for a product on sale and warning for an archived one.
func (s ProductStatus) Color() schema.Color {
	switch s {
	case ProductStatusActive:
		return schema.ColorSuccess
	case ProductStatusArchived:
		return schema.ColorWarning
	default:
		return schema.ColorGray
	}
}

// Icon returns the icon the panel shows beside the status: a pencil for a
// draft, a check for a product on sale and a box for an archived one.
func (s ProductStatus) Icon() schema.Icon {
	switch s {
	case ProductStatusActive:
		return schema.IconCircleCheck
	case ProductStatusArchived:
		return schema.IconArchive
	default:
		return schema.IconPencil
	}
}

// Product is an item of the catalog, on one of its shelves. Its URLs name it
// by its slug. A new product takes its stock, status and featured flag from
// the columns' defaults, none in stock and a draft that the home page
// doesn't feature, unless it sets them.
type Product struct {
	model.Model

	ID          int64           `json:"id"`
	CategoryID  int64           `json:"category_id"`
	Name        string          `json:"name"`
	Slug        string          `json:"slug"`
	SKU         string          `json:"sku" db:"sku"`
	Description *string         `json:"description"`
	Price       numeric.Decimal `json:"price"`
	Stock       int             `json:"stock" db:",default"`
	Status      ProductStatus   `json:"status" db:",default"`
	Featured    bool            `json:"featured" db:",default"`
	CreatedAt   time.Time       `json:"created_at"`
	UpdatedAt   time.Time       `json:"updated_at"`
	DeletedAt   *time.Time      `json:"deleted_at"`
	// StockLevels is the stock the warehouse keeps: it reorders below the
	// low end, up to the high end.
	StockLevels *db.JSON[[2]int] `json:"stock_levels"`
	// Keywords are words the store's search matches besides the name, such
	// as "earbuds" for headphones, joined by commas.
	Keywords *string `json:"keywords"`
	// Specifications is the specifications table of the store page, as
	// "Weight" and "250 g".
	Specifications *db.JSON[map[string]string] `json:"specifications"`
	// StructuredData is the JSON-LD that the store page adds to the
	// product's own for search engines.
	StructuredData *string `json:"structured_data"`
	// SalePrice is the price while the product is on sale, from SaleStartsAt
	// to SaleEndsAt.
	SalePrice    *numeric.Decimal `json:"sale_price"`
	SaleStartsAt *time.Time       `json:"sale_starts_at"`
	SaleEndsAt   *time.Time       `json:"sale_ends_at"`
	// Manual is the path of the product's manual, a PDF on the public disk,
	// and ManualName the name its file had when it was uploaded, which the
	// store downloads it under.
	Manual     *string `json:"manual"`
	ManualName *string `json:"manual_name"`
	// Images are the paths of the product's photos on the public disk, the
	// first the cover on the store's pages.
	Images *db.JSON[[]string] `json:"images"`
	// Cost is what the shop pays its supplier for one, which only the admins
	// see.
	Cost *numeric.Decimal `json:"cost"`
	// Colors are the colors the product comes in, as CSS colors such as
	// "#1f2937".
	Colors *db.JSON[[]string] `json:"colors"`
	//#region forms/translatable-fields/model
	// Summary is the line under the name on the store page, in each of the
	// shop's languages, as {"en": "Soft linen, washed", "vi": "Vải lanh mềm,
	// đã giặt"}.
	Summary *db.JSON[any] `json:"summary"`
	//#endregion forms/translatable-fields/model
	// ReorderBelow is the product's own reorder point, which the Stock alerts
	// plugin keeps in its own table, nil for the deployment's threshold.
	ReorderBelow *int `json:"reorder_below" db:"-"`
	// TagSlugs are the slugs of the product's tags, which its product_tag
	// rows hold: a checkbox list over a related value reads and writes them
	// there, beside the Tags relationship.
	TagSlugs []string `json:"tag_slugs,omitzero" db:"-"`
	// TagNames are the names of the product's tags, which a tags input over a
	// related value reads from the product_tag rows and writes there.
	TagNames []string `json:"tag_names,omitzero" db:"-"`
	// Certificates are the uploads that a product's form adds to its safety
	// certificates, which a related value stores on a disk.
	Certificates []string `json:"certificates,omitzero" db:"-"`

	Category *Category `json:"category,omitzero" model:"belongs_to"`
	Tags     []Tag     `json:"tags,omitzero" model:"belongs_to_many"`
	//#region getting-started/tutorial-orders/5
	OrderItems []OrderItem `json:"order_items,omitzero" model:"has_many"`
	//#endregion getting-started/tutorial-orders/5
	// OrderItemsExists is whether any order holds the product.
	OrderItemsExists *bool `json:"order_items_exists,omitzero" model:"exists=order_items"`
}

// RouteKeyName names a product in its URLs by its slug.
func (Product) RouteKeyName() string {
	return "slug"
}

// ProductTag is a product's tag, the row of product_tag that links them:
// whether the team chose the tag on the product's form, which the store lists
// first.
type ProductTag struct {
	Curated bool `json:"curated"`
}

// Tag is a label that the store's search and collections find products by,
// such as Wireless or Gift idea, linked to its products through the
// product_tag join table, whose rows a product's form writes.
type Tag struct {
	model.Model

	ID        int64     `json:"id"`
	Name      string    `json:"name"`
	Slug      string    `json:"slug"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}
