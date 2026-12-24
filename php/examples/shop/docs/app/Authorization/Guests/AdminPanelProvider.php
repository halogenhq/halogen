<?php

declare(strict_types=1);

namespace Docs\Authorization\Guests;

// #region users-and-access/authorization/guest-access-panel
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
            ->guestAccess()
            ->resources([CatalogResource::class]);
    }
}
// #endregion users-and-access/authorization/guest-access-panel
