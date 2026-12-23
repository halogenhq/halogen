<?php

declare(strict_types=1);

namespace App\Plugins;

use Halogen\AssetModule;
use Halogen\Panel;
use Halogen\Plugin;

/** Draws the field of a product's reorder point, which `ReorderPoints` keeps. */
final class ProductReorderPoints implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'reorder-points';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->assetModules([
            AssetModule::embedded('reorder-points', __DIR__.'/reorder-points', 'reorder-points.js')
                ->components(['StockAlertsReorderPoint'])
                ->stylesheets(['reorder-points.css'])
                ->schema(1),
        ]);
    }
}
