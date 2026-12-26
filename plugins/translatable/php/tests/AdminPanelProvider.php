<?php

declare(strict_types=1);

namespace Halogen\Translatable\Tests;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Translatable\TranslatableDriver;
use Illuminate\Foundation\Auth\User;
use Illuminate\Support\Facades\Gate;

final class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(fn () => Gate::define('open-admin', fn (User $user): bool => true));
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->contentLocale('en', 'English')
            ->contentLocale('vi', 'Tiếng Việt')
            ->translationDriver(TranslatableDriver::class)
            ->resources([MeetupResource::class]);
    }
}
