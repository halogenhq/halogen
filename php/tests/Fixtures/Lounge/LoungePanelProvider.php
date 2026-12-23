<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lounge;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

final class LoungePanelProvider extends PanelProvider
{
    /** @var list<string> */
    public static array $deleted = [];

    public function panel(): Panel
    {
        return Panel::make('lounge')->renderer(PlainRenderer::class)->accessFor('open-lounge')
            ->pages([DoorPage::class])->resources([PatronResource::class])
            ->passwordReset()->registration(SignUp::class)->emailVerification()->profile(ProfilePage::class)
            ->accountDeletionFor('close-account')
            ->onAccountDeletion(function (Patron $patron): void {
                self::$deleted[] = $patron->email;
            });
    }
}
