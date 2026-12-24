<?php

declare(strict_types=1);

namespace Docs\Integrations\Assistant;

use App\Models\User;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class ScreenServiceProvider extends ServiceProvider
{
    // #region integrations/screens/assistant
    public function boot(): void
    {
        // The admins share the screens that they save with the rest of the team.
        Gate::define('share-screens', fn (User $user): bool => $user->isAdmin());
    }
    // #endregion integrations/screens/assistant
}
