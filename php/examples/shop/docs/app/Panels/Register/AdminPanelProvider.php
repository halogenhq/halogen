<?php

declare(strict_types=1);

namespace Docs\Panels\Register;

use App\Admin\OrderResource;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        // #region panels/index/register
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->resources([OrderResource::class]);
        // #endregion panels/index/register
    }
}
