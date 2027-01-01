<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Harbour;

use Halogen\Accounts\AppAuthentication;
use Halogen\Accounts\MultiFactorAuthentication;
use Halogen\Accounts\SocialProvider;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Schema\Icon;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

final class HarbourPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('harbour')->renderer(PlainRenderer::class)->accessFor('enter-harbour')->activityLog()
            ->resources([SailorResource::class])->profile(ProfilePage::class)->accountDeletion()
            ->loginField('name')->passwordReset()->emailChangeVerification()->impersonation()
            ->multiFactorAuthentication(MultiFactorAuthentication::make()->app(AppAuthentication::make()))
            ->socialLogin([
                SocialProvider::make('github')->icon(Icon::GitBranch)->scopes(['read:org']),
                SocialProvider::make('google')->with(['prompt' => 'select_account', 'hd' => 'example.com']),
                SocialProvider::make('gitlab')->label('Our GitLab'),
            ])
            ->timebox(600);
    }
}
