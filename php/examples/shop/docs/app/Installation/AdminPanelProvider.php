<?php

declare(strict_types=1);

namespace Docs\Installation;

use App\Enums\Role;
use App\Models\User;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Illuminate\Support\Facades\Gate;

class AdminPanelProvider extends PanelProvider
{
    // #region getting-started/installation/5
    public function register(): void
    {
        $this->booting(fn () => Gate::define('open-admin', fn (User $user): bool => $user->role === Role::Admin));
    }
    // #endregion getting-started/installation/5

    public function panel(): Panel
    {
        return Panel::make('admin')->renderer(React::class)->accessFor('open-admin');
    }
}
