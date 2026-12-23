<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\Appearance;
use Halogen\Http\AssetModules;
use Halogen\Http\Bundle;
use Halogen\Http\Failure;
use Halogen\Http\PanelStylesheets;
use Halogen\Http\SharedPanel;
use Halogen\PanelDefinition;
use Halogen\Schema\Auth;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Middleware;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final class HandlePanelRequests extends Middleware
{
    protected $rootView = 'halogen::app';

    public function __construct(private readonly PanelDefinition $panel, private readonly Bundle $bundle, private readonly AssetModules $modules, private readonly PanelStylesheets $stylesheets, private readonly SharedPanel $shared, private readonly Failure $failure) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next)
    {
        // These are the host's, for its own pages: its server renders no page of the panel, and has no file of one.
        config(['inertia.ssr.enabled' => false, 'inertia.pages.ensure_pages_exist' => false]);
        // A browser's history keeps the pages of a user who logged out.
        Inertia::encryptHistory($this->panel->encryptsHistory);

        $response = parent::handle($request, fn (Request $request): Response => $this->failure->answer($request, $next($request)));
        $response->headers->set('Accept-CH', Appearance::HINT);
        $response->setVary(Appearance::HINT, replace: false);

        return $response;
    }

    public function version(Request $request): string
    {
        return $this->bundle->version().$this->modules->version().$this->stylesheets->version().$this->panel->look->version();
    }

    /** @return array<mixed> */
    public function share(Request $request): array
    {
        return [
            ...parent::share($request),
            'auth' => fn (): Auth => $this->shared->auth($request),
            'panel' => fn (): array => $this->shared->panel($request),
            $this->shared,
            // The tenant menu asks for them as it opens.
            ...($request->route('tenant') === null ? [] : ['tenants' => Inertia::optional(fn () => $this->shared->tenants($request))]),
        ];
    }
}
