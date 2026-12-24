<?php

declare(strict_types=1);

namespace Docs\Integrations\Assistant;

// #region integrations/assistant/visible-for
use App\Models\User;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        // The admins ask the assistant, and the rest of the team works in the panel's pages.
        Gate::define('use-assistant', fn (User $user): bool => $user->isAdmin());
    }
}
// #endregion integrations/assistant/visible-for
