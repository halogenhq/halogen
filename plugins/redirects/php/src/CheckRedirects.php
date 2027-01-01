<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Facades\Gate;

/** The plugin that the plugin directory's check boots, with the ability that an application defines. */
final class CheckRedirects
{
    public static function make(): Redirects
    {
        Gate::define('manageRedirects', fn (Authenticatable $user): bool => true);

        return Redirects::make();
    }
}
