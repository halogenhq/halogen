<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Facades\Gate;

/** The plugin that the plugin directory's check boots, with the abilities that an application defines. */
final class CheckWebhooks
{
    public static function make(): Webhooks
    {
        Gate::define('viewWebhooks', fn (Authenticatable $user): bool => true);
        Gate::define('manageWebhooks', fn (Authenticatable $user): bool => true);

        return Webhooks::make();
    }
}
