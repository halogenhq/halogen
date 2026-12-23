<?php

declare(strict_types=1);

namespace Tests\Samples;

use App\Models\User;
use Docs\Users\Impersonation\UserPolicy;
use Docs\Users\Snippets;
use Illuminate\Support\Facades\Gate;
use Tests\ServesPanel;

/** The panel of the page on impersonation. */
final class Team
{
    public static function serve(): void
    {
        Gate::policy(User::class, UserPolicy::class);
        ServesPanel::serve(Snippets::impersonation());
    }
}
