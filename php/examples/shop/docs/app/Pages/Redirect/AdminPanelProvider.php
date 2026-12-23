<?php

declare(strict_types=1);

namespace Docs\Pages\Redirect;

// #region resources/pages/edit-page-2
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\RedirectPage;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->resourceCreatePageRedirect(RedirectPage::View)
            ->resourceEditPageRedirect(RedirectPage::Index);
    }
}
// #endregion resources/pages/edit-page-2
