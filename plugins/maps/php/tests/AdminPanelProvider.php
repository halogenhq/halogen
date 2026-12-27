<?php

declare(strict_types=1);

namespace Halogen\Maps\Tests;

use Halogen\Maps\Maps;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Illuminate\Support\Facades\Gate;

final class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(fn () => Gate::define('open-admin', fn (Member $user): bool => true));
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->localeUsing(fn (): string => app()->getLocale())
            ->resources([VenueResource::class])
            ->plugins([Maps::make()]);
    }
}
