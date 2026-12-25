<?php

declare(strict_types=1);

namespace Docs\Plugins\Tagged;

use Acme\TagManager\TagManager;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region extending/publish-a-plugin/application-tag-model
            ->plugins([TagManager::make(Tag::class)]);
        // #endregion extending/publish-a-plugin/application-tag-model
    }
}
