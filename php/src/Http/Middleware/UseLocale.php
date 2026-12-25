<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\I18n\Catalogs;
use Halogen\I18n\ChosenLocale;
use Halogen\PanelDefinition;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Answers in the user's language, the application's own words and Carbon's dates with it.
 *
 * @internal
 */
final readonly class UseLocale
{
    public function __construct(private Application $app, private Catalogs $catalogs) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $panel = $this->app->make(PanelDefinition::class);
        $before = $this->app->getLocale();
        $asked = $panel->languages->localeUsing === null ? ChosenLocale::of($request) : ($panel->languages->localeUsing)($request);
        $locale = ($asked === null ? null : $this->catalogs->negotiate($panel, $asked)) ?? $panel->languages->locale ?? $before;
        if ($locale === $before) {
            return $next($request);
        }
        $this->app->setLocale($locale);
        try {
            return $next($request);
        } finally {
            // A long-lived worker answers the next request in the application's.
            $this->app->setLocale($before);
        }
    }
}
