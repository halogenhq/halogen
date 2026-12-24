<?php

declare(strict_types=1);

namespace Docs\Results\Data;

use App\Models\Product;

/** Stands for a client of the warehouse's system. */
final class Shelves
{
    /** Moves the product, and returns the shelf that it stood on. */
    public function move(Product $product, string $shelf): string
    {
        return $product->slug === $shelf ? $shelf : 'A-1';
    }
}
