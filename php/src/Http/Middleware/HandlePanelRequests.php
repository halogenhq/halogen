<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\Appearance;
use Halogen\Http\Bundle;
use Halogen\Http\SharedPanel;
use Illuminate\Http\Request;
use Inertia\Middleware;

/** @internal */
final class HandlePanelRequests extends Middleware
{
    protected $rootView = 'halogen::app';

    public function __construct(private readonly Bundle $bundle, private readonly SharedPanel $shared) {}

    public function handle(Request $request, Closure $next)
    {
        // These are the host's, for its own pages: its server renders no page of the panel, and has no file of one.
        config(['inertia.ssr.enabled' => false, 'inertia.pages.ensure_pages_exist' => false]);

        $response = parent::handle($request, $next);
        $response->headers->set('Accept-CH', Appearance::HINT);
        $response->setVary(Appearance::HINT, replace: false);

        return $response;
    }

    public function version(Request $request): string
    {
        return $this->bundle->version();
    }

    /** @return array<string, mixed> */
    public function share(Request $request): array
    {
        return [...parent::share($request), ...$this->shared->props($request)];
    }
}
