<?php

declare(strict_types=1);

namespace Docs\Pages\Redirect;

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
            ->accessFor('open-admin')
            // #region resources/pages/edit-page-2
            ->resourceCreatePageRedirect(RedirectPage::View)
            ->resourceEditPageRedirect(RedirectPage::Index);
        // #endregion resources/pages/edit-page-2
    }
}
