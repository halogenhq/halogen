use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::str::Str;

use crate::models::{Category, Product, ProductStatus};

/// The shelves, each with its parent's slug: the top-level ones first.
const CATEGORIES: [(&str, Option<&str>); 8] = [
    ("Audio", None),
    ("Kitchen", None),
    ("Workspace", None),
    ("Bags", None),
    ("Headphones", Some("audio")),
    ("Speakers", Some("audio")),
    ("Coffee", Some("kitchen")),
    ("Cookware", Some("kitchen")),
];

/// A product of the catalog, as its store page shows it.
struct Item {
    name: &'static str,
    category: &'static str,
    sku: &'static str,
    price: &'static str,
    stock: i32,
    status: ProductStatus,
    featured: bool,
    /// The opening line of the product's description.
    pitch: &'static str,
}

const ITEMS: [Item; 18] = [
    Item {
        name: "Aria Wireless Headphones",
        category: "headphones",
        sku: "AUD-1001",
        price: "249.00",
        stock: 25,
        status: ProductStatus::Active,
        featured: true,
        pitch: "Adaptive noise cancelling and 40 hours of battery in a frame that weighs 250 grams.",
    },
    Item {
        name: "Pulse Sport Earbuds",
        category: "headphones",
        sku: "AUD-1002",
        price: "129.00",
        stock: 64,
        status: ProductStatus::Active,
        featured: false,
        pitch: "Sweat-proof earbuds with ear hooks that stay put on a long run.",
    },
    Item {
        name: "Studio Monitor Headphones",
        category: "headphones",
        sku: "AUD-1003",
        price: "189.00",
        stock: 8,
        status: ProductStatus::Active,
        featured: false,
        pitch: "A flat, honest sound for mixing, with a coiled cable you can replace.",
    },
    Item {
        name: "Echo Bookshelf Speakers",
        category: "speakers",
        sku: "AUD-2001",
        price: "349.00",
        stock: 12,
        status: ProductStatus::Active,
        featured: true,
        pitch: "A pair of walnut speakers that fill a living room without a subwoofer.",
    },
    Item {
        name: "Drift Portable Speaker",
        category: "speakers",
        sku: "AUD-2002",
        price: "89.00",
        stock: 40,
        status: ProductStatus::Active,
        featured: false,
        pitch: "Waterproof, floats, and plays for a whole day at the beach.",
    },
    Item {
        name: "Halo Smart Speaker",
        category: "speakers",
        sku: "AUD-2003",
        price: "119.00",
        stock: 0,
        status: ProductStatus::Archived,
        featured: false,
        pitch: "Room-filling sound with a light ring that shows what it hears.",
    },
    Item {
        name: "Pour-Over Coffee Set",
        category: "coffee",
        sku: "KIT-1001",
        price: "59.00",
        stock: 52,
        status: ProductStatus::Active,
        featured: true,
        pitch: "A glass dripper, a carafe and a gooseneck kettle for a slow morning cup.",
    },
    Item {
        name: "Burr Coffee Grinder",
        category: "coffee",
        sku: "KIT-1002",
        price: "149.00",
        stock: 17,
        status: ProductStatus::Active,
        featured: false,
        pitch: "Forty grind settings, from espresso to cold brew, with steel conical burrs.",
    },
    Item {
        name: "Ceramic Travel Mug",
        category: "coffee",
        sku: "KIT-1003",
        price: "24.00",
        stock: 120,
        status: ProductStatus::Active,
        featured: false,
        pitch: "A double-walled ceramic mug that keeps coffee hot for an hour.",
    },
    Item {
        name: "Cast Iron Skillet",
        category: "cookware",
        sku: "KIT-2001",
        price: "45.00",
        stock: 33,
        status: ProductStatus::Active,
        featured: false,
        pitch: "Seasoned and ready to cook on, on any stove or over a campfire.",
    },
    Item {
        name: "Chef's Knife",
        category: "cookware",
        sku: "KIT-2002",
        price: "98.00",
        stock: 21,
        status: ProductStatus::Active,
        featured: false,
        pitch: "A 20 cm blade of hardened steel, balanced for long evenings of prep.",
    },
    Item {
        name: "Linen Apron",
        category: "cookware",
        sku: "KIT-2003",
        price: "32.00",
        stock: 0,
        status: ProductStatus::Draft,
        featured: false,
        pitch: "Washed linen with deep pockets and straps that cross at the back.",
    },
    Item {
        name: "Aluminum Laptop Stand",
        category: "workspace",
        sku: "WRK-1001",
        price: "69.00",
        stock: 45,
        status: ProductStatus::Active,
        featured: false,
        pitch: "Lifts a laptop to eye level and folds flat into a bag.",
    },
    Item {
        name: "Mechanical Keyboard",
        category: "workspace",
        sku: "WRK-1002",
        price: "159.00",
        stock: 14,
        status: ProductStatus::Active,
        featured: true,
        pitch: "A compact board with hot-swappable switches and a solid aluminum case.",
    },
    Item {
        name: "Felt Desk Mat",
        category: "workspace",
        sku: "WRK-1003",
        price: "29.00",
        stock: 80,
        status: ProductStatus::Active,
        featured: false,
        pitch: "Merino wool felt that softens the desk and quiets the keyboard.",
    },
    Item {
        name: "Canvas Weekender Bag",
        category: "bags",
        sku: "BAG-1001",
        price: "139.00",
        stock: 19,
        status: ProductStatus::Active,
        featured: false,
        pitch: "Waxed canvas and leather handles, sized for a carry-on.",
    },
    Item {
        name: "Roll-Top Backpack",
        category: "bags",
        sku: "BAG-1002",
        price: "119.00",
        stock: 27,
        status: ProductStatus::Active,
        featured: false,
        pitch: "Waterproof, with a padded sleeve for a 16-inch laptop.",
    },
    Item {
        name: "Leather Card Wallet",
        category: "bags",
        sku: "BAG-1003",
        price: "49.00",
        stock: 0,
        status: ProductStatus::Draft,
        featured: false,
        pitch: "Six cards and a few folded notes in vegetable-tanned leather.",
    },
];

/// The catalog: eight shelves, two levels deep, and eighteen products on them.
#[seeder]
pub async fn catalog() -> laravel::Result<()> {
    for (name, parent) in CATEGORIES {
        let parent_id = match parent {
            Some(slug) => Some(category(slug).await?.id),
            None => None,
        };
        create!(Category {
            parent_id,
            name,
            slug: name.slug(),
        })
        .await?;
    }

    for item in ITEMS {
        create!(Product {
            category_id: category(item.category).await?.id,
            name: item.name,
            slug: item.name.slug(),
            sku: item.sku,
            description: description(item.pitch),
            price: item.price.parse::<Decimal>()?,
            stock: item.stock,
            status: item.status,
            featured: item.featured,
        })
        .await?;
    }

    Ok(())
}

async fn category(slug: &str) -> laravel::Result<Category> {
    Category::query()
        .filter(Category::slug.eq(slug))
        .first_or_fail()
        .await
}

/// The store page's description, as the rich editor writes its HTML.
fn description(pitch: &str) -> String {
    format!(
        "<p>{pitch}</p><h2>Why you'll love it</h2><ul><li><p>Designed in-house and tested for a year of daily \
         use</p></li><li><p>Free shipping on orders over $75</p></li><li><p>Two-year warranty and 30-day \
         returns</p></li></ul>"
    )
}
