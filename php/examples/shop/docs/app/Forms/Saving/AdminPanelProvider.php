<?php

declare(strict_types=1);

namespace Docs\Forms\Saving;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region forms/drafts-and-autosave/2
            ->withoutUnsavedChangesAlerts();
        // #endregion forms/drafts-and-autosave/2
    }
}
