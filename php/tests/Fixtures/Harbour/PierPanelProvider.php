<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Harbour;

use Halogen\Accounts\AppAuthentication;
use Halogen\Accounts\MultiFactorAuthentication;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

/** Another panel of the same users, which lets nobody act as another. */
final class PierPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('pier')->renderer(PlainRenderer::class)->accessFor('enter-harbour')->profile(ProfilePage::class)->withoutDevices()
            ->multiFactorAuthentication(MultiFactorAuthentication::make()->app(AppAuthentication::make()));
    }
}
