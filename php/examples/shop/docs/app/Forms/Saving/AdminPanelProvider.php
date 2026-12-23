<?php

declare(strict_types=1);

namespace Docs\Forms\Saving;

// #region forms/drafts-and-autosave/2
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
            ->withoutUnsavedChangesAlerts();
    }
}
// #endregion forms/drafts-and-autosave/2
