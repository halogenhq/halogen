<?php

declare(strict_types=1);

namespace Docs\Panels\Smallest;

// #region panels/configuration/1
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin');
    }
}
// #endregion panels/configuration/1
