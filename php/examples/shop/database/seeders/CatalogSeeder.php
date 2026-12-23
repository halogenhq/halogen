<?php

declare(strict_types=1);

namespace Database\Seeders;

use App\Enums\ProductStatus;
use App\Models\Category;
use App\Models\Product;
use Illuminate\Database\Seeder;
use Illuminate\Support\Str;

final class CatalogSeeder extends Seeder
{
    // Each category with its parent's slug, the parents first.
    private const array SHELVES = [
        'Audio' => null,
        'Kitchen' => null,
        'Workspace' => null,
        'Bags' => null,
        'Headphones' => 'audio',
        'Speakers' => 'audio',
        'Coffee' => 'kitchen',
        'Cookware' => 'kitchen',
    ];

    // Each product's name, category, SKU, price, stock, status, whether it's featured and its pitch.
    private const array PRODUCTS = [
        ['Aria Wireless Headphones', 'headphones', 'AUD-1001', '249.00', 25, ProductStatus::Active, true, 'Adaptive noise cancelling and 40 hours of battery in a frame that weighs 250 grams.'],
        ['Pulse Sport Earbuds', 'headphones', 'AUD-1002', '129.00', 64, ProductStatus::Active, false, 'Sweat-proof earbuds with ear hooks that stay put on a long run.'],
        ['Studio Monitor Headphones', 'headphones', 'AUD-1003', '189.00', 8, ProductStatus::Active, false, 'A flat, honest sound for mixing, with a coiled cable you can replace.'],
        ['Echo Bookshelf Speakers', 'speakers', 'AUD-2001', '349.00', 12, ProductStatus::Active, true, 'A pair of walnut speakers that fill a living room without a subwoofer.'],
        ['Drift Portable Speaker', 'speakers', 'AUD-2002', '89.00', 40, ProductStatus::Active, false, 'Waterproof, floats, and plays for a whole day at the beach.'],
        ['Halo Smart Speaker', 'speakers', 'AUD-2003', '119.00', 0, ProductStatus::Archived, false, 'Room-filling sound with a light ring that shows what it hears.'],
        ['Pour-Over Coffee Set', 'coffee', 'KIT-1001', '59.00', 52, ProductStatus::Active, true, 'A glass dripper, a carafe and a gooseneck kettle for a slow morning cup.'],
        ['Burr Coffee Grinder', 'coffee', 'KIT-1002', '149.00', 17, ProductStatus::Active, false, 'Forty grind settings, from espresso to cold brew, with steel conical burrs.'],
        ['Ceramic Travel Mug', 'coffee', 'KIT-1003', '24.00', 120, ProductStatus::Active, false, 'A double-walled ceramic mug that keeps coffee hot for an hour.'],
        ['Cast Iron Skillet', 'cookware', 'KIT-2001', '45.00', 33, ProductStatus::Active, false, 'Seasoned and ready to cook on, on any stove or over a campfire.'],
        ['Chef\'s Knife', 'cookware', 'KIT-2002', '98.00', 21, ProductStatus::Active, false, 'A 20 cm blade of hardened steel, balanced for long evenings of prep.'],
        ['Linen Apron', 'cookware', 'KIT-2003', '32.00', 0, ProductStatus::Draft, false, 'Washed linen with deep pockets and straps that cross at the back.'],
        ['Aluminum Laptop Stand', 'workspace', 'WRK-1001', '69.00', 45, ProductStatus::Active, false, 'Lifts a laptop to eye level and folds flat into a bag.'],
        ['Mechanical Keyboard', 'workspace', 'WRK-1002', '159.00', 14, ProductStatus::Active, true, 'A compact board with hot-swappable switches and a solid aluminum case.'],
        ['Felt Desk Mat', 'workspace', 'WRK-1003', '29.00', 80, ProductStatus::Active, false, 'Merino wool felt that softens the desk and quiets the keyboard.'],
        ['Canvas Weekender Bag', 'bags', 'BAG-1001', '139.00', 19, ProductStatus::Active, false, 'Waxed canvas and leather handles, sized for a carry-on.'],
        ['Roll-Top Backpack', 'bags', 'BAG-1002', '119.00', 27, ProductStatus::Active, false, 'Waterproof, with a padded sleeve for a 16-inch laptop.'],
        ['Leather Card Wallet', 'bags', 'BAG-1003', '49.00', 0, ProductStatus::Draft, false, 'Six cards and a few folded notes in vegetable-tanned leather.'],
    ];

    public function run(): void
    {
        foreach (self::SHELVES as $name => $parent) {
            Category::query()->create([
                'name' => $name,
                'slug' => Str::slug($name),
                'parent_id' => $parent === null ? null : $this->category($parent),
            ]);
        }

        foreach (self::PRODUCTS as [$name, $category, $sku, $price, $stock, $status, $isFeatured, $pitch]) {
            Product::query()->create([
                'category_id' => $this->category($category),
                'name' => $name,
                'slug' => Str::slug($name),
                'sku' => $sku,
                'description' => $this->description($pitch),
                'price' => $price,
                'stock' => $stock,
                'status' => $status,
                'featured' => $isFeatured,
            ]);
        }
    }

    private function category(string $slug): int
    {
        return Category::query()->where('slug', $slug)->firstOrFail()->id;
    }

    /** As the rich editor writes its HTML. */
    private function description(string $pitch): string
    {
        return "<p>{$pitch}</p><h2>Why you'll love it</h2><ul><li><p>Designed in-house and tested for a year of daily "
            .'use</p></li><li><p>Free shipping on orders over $75</p></li><li><p>Two-year warranty and 30-day '
            .'returns</p></li></ul>';
    }
}
