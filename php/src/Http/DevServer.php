<?php

declare(strict_types=1);

namespace Halogen\Http;

use Illuminate\Support\Facades\Vite;

/**
 * The application's running Vite dev server, which serves no page outside of debug mode.
 *
 * @internal
 */
final readonly class DevServer
{
    public static function url(): ?string
    {
        return config()->boolean('app.debug') && Vite::isRunningHot() ? Vite::devServerUrl() : null;
    }
}
