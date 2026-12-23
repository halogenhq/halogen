<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Finder;

use Halogen\Action\Key;
use Halogen\Action\KeyBinding;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

final class FinderPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('finder')->renderer(PlainRenderer::class)->accessFor('open-admin')
            ->resources([PostResource::class, PersonResource::class])
            ->globalSearchProviders([HelpCenter::class])
            ->globalSearchDebounce(200)
            ->globalSearchKeyBindings(KeyBinding::make(Key::K)->primary(), KeyBinding::make(Key::Slash));
    }
}
