<?php

declare(strict_types=1);

namespace Docs\CustomPages;

use Illuminate\Foundation\Configuration\ApplicationBuilder;
use Illuminate\Foundation\Configuration\Middleware;

final class GuestsToPanel
{
    public static function configure(ApplicationBuilder $application): ApplicationBuilder
    {
        return $application
            // #region panels/pages/own-html
            ->withMiddleware(function (Middleware $middleware): void {
                $middleware->redirectGuestsTo(fn () => route('halogen.admin.login'));
            });
        // #endregion panels/pages/own-html
    }
}
