<?php

declare(strict_types=1);

namespace Halogen\Barcodes\Tests;

use Halogen\Barcodes\Barcodes;
use Halogen\Eloquent\Columns;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class StrayPanelProvider extends PanelProvider
{
    public static string $column = '';

    public static bool $hasResource = true;

    public function panel(): Panel
    {
        return Panel::make('stray')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->resources(self::$hasResource ? [ProductResource::class] : [])
            ->plugins([Barcodes::make()->opens((new Columns(Product::class))->{self::$column})]);
    }
}
