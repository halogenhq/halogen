<?php

declare(strict_types=1);

namespace Docs\Plugins\Links;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region extending/build-a-plugin/reference-1
            ->plugins([CatalogLinks::make()->navigationGroup('Catalog')]);
        // #endregion extending/build-a-plugin/reference-1
    }
}
