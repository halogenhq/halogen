<?php

declare(strict_types=1);

namespace Docs\Installation\Generated;

// #region getting-started/installation/4
use App\Models\User;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Illuminate\Support\Facades\Gate;

class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        // Opens the panel to every user in local development and in tests only. Replace it with your own rule, such as a role.
        $this->booting(fn () => Gate::define('open-admin', fn (User $user): bool => $this->app->environment('local', 'testing')));
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->resources([
                //
            ]);
    }
}
// #endregion getting-started/installation/4
