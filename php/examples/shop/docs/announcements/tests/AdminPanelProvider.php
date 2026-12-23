<?php

declare(strict_types=1);

namespace Acme\Announcements\Tests;

// #region test-and-deploy/test-extensions/3
use Acme\Announcements\Announcements;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Illuminate\Support\Facades\Gate;

class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(fn () => Gate::define('open-admin', fn (Colleague $user): bool => true));
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->plugins([Announcements::make()]);
    }
}
// #endregion test-and-deploy/test-extensions/3
