<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Facades\Gate;

/** The plugin that the plugin directory's check boots, with the abilities that an application defines. */
final class CheckEmailTexts
{
    public static function make(): EmailTexts
    {
        Gate::define('viewEmailTexts', fn (Authenticatable $user): bool => true);
        Gate::define('manageEmailTexts', fn (Authenticatable $user): bool => true);

        return EmailTexts::make();
    }
}
