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

    public static ?string $guard = null;

    public static ?int $idle = null;

    public static ?int $lifetime = null;

    public function panel(): Panel
    {
        $panel = Panel::make('lounge');
        if (self::$guard !== null) {
            $panel->guard(self::$guard);
        }
        if (self::$idle !== null) {
            $panel->idleTimeout(self::$idle);
        }
        if (self::$lifetime !== null) {
            $panel->loginLifetime(self::$lifetime);
        }

        return $panel->renderer(PlainRenderer::class)->accessFor('open-lounge')
            ->pages([DoorPage::class])->resources([PatronResource::class])
            ->passwordReset()->registration(SignUp::class)->emailVerification()->profile(ProfilePage::class)
            ->accountDeletionFor('close-account')
            ->onAccountDeletion(function (Patron $patron): void {
                self::$deleted[] = $patron->email;
            });
    }
}
