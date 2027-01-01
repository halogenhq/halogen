<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Facades\Gate;

/** The plugin that the plugin directory's check boots, with the abilities that an application defines. */
final class CheckDocuments
{
    public static function make(): Documents
    {
        Gate::define('viewDocuments', fn (Authenticatable $user): bool => true);
        Gate::define('manageDocuments', fn (Authenticatable $user): bool => true);

        return Documents::make();
    }
}
