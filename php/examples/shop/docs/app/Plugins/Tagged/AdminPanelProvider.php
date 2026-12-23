<?php

declare(strict_types=1);

namespace Docs\Plugins\Tagged;

// #region extending/publish-a-plugin/application-tag-model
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
            ->accessFor('view-panel')
            ->plugins([TagManager::make(Tag::class)]);
    }
}
// #endregion extending/publish-a-plugin/application-tag-model
