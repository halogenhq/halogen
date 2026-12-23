<?php

declare(strict_types=1);

namespace Halogen\Health\Tests;

use Halogen\Health\Health;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Illuminate\Support\Facades\Gate;

final class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(function (): void {
            Gate::define('open-admin', fn (Member $user): bool => true);
            Gate::define('viewHealth', fn (Member $user): bool => $user->sees);
            Gate::define('runHealthChecks', fn (Member $user): bool => $user->runs);
        });
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->pages([Home::class])
            ->localeUsing(fn (): string => app()->getLocale())
            ->plugins([Health::make()->navigationGroup('Administration')]);
    }
}
