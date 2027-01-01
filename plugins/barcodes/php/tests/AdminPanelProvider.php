<?php

declare(strict_types=1);

namespace Halogen\Barcodes\Tests;

use Halogen\Barcodes\Barcodes;
use Halogen\Eloquent\Columns;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Illuminate\Support\Facades\Gate;

final class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(fn () => Gate::define('open-admin', fn (Member $user): bool => true));
    }

    public function panel(): Panel
    {
        $product = new Columns(Product::class);

        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->localeUsing(fn (): string => app()->getLocale())
            ->resources([ProductResource::class])
            ->plugins([Barcodes::make()->opens($product->barcode)->opens($product->sku)]);
    }
}
