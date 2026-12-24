<?php

declare(strict_types=1);

namespace Docs\Panels\Defaults;

use Halogen\Form\FormDefaults;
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
            // #region forms/field-basics/31
            ->formDefaults(FormDefaults::make()->withoutTrim()->withoutSeconds()->liveValidation());
        // #endregion forms/field-basics/31
    }
}
