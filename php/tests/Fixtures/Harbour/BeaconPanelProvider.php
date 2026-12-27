<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Harbour;

use Halogen\Accounts\AppAuthentication;
use Halogen\Accounts\MultiFactorAuthentication;
use Halogen\Accounts\SocialProvider;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

/** Another panel of the same users, whose passwords it never takes. */
final class BeaconPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('beacon')->renderer(PlainRenderer::class)->accessFor('enter-harbour')
            ->profile(ProfilePage::class)->accountDeletion()->emailChangeVerification()
            ->multiFactorAuthentication(MultiFactorAuthentication::make()->app(AppAuthentication::make()))
            ->socialLogin([SocialProvider::make('github')])
            ->withoutPasswordLogin();
    }
}
