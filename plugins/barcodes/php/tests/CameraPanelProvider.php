<?php

declare(strict_types=1);

namespace Halogen\Barcodes\Tests;

use Halogen\Barcodes\Barcodes;
use Halogen\Eloquent\Columns;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class CameraPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('camera')
            ->path('camera')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->resources([ProductResource::class])
            ->plugins([Barcodes::make()->opens((new Columns(Product::class))->barcode)->camera()]);
    }
}
