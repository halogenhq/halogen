<?php

declare(strict_types=1);

namespace Tests;

use App\Models\Product;
use Docs\RecordPages\ProductResource;
use Halogen\Navigation\SubNavigationPage;
use Halogen\RecordPage;

/** The products with one page of the record that a sample shows. */
final class ProductPageResource extends ProductResource
{
    protected string $model = Product::class;

    /** @param class-string<RecordPage<Product, *>> $page */
    public function __construct(private readonly string $page) {}

    public function recordSubNavigation(): array
    {
        return [SubNavigationPage::edit(), SubNavigationPage::page($this->page)];
    }
}
