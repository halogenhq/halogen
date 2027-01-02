<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\Appearance;
use Halogen\Http\AssetVersion;
use Halogen\Http\Failure;
use Halogen\Http\SharedPanel;
use Halogen\PanelDefinition;
use Halogen\Schema\Auth;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Inertia\Inertia;
use Inertia\Middleware;
use Inertia\ResponseFactory;
use Inertia\Support\Header;
use Symfony\Component\HttpFoundation\RedirectResponse;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final class HandlePanelRequests extends Middleware
{
    protected $rootView = 'halogen::app';

    public function __construct(private readonly PanelDefinition $panel, private readonly AssetVersion $version, private readonly SharedPanel $shared, private readonly Failure $failure) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next)
    {
        // It's the host's, for its own pages: it has no file of the panel's.
        config(['inertia.pages.ensure_pages_exist' => false]);
        // Octane keeps the host's for its next page, which the panel's settings would reach.
        $host = app(ResponseFactory::class);
        Inertia::swap(clone $host);
        try {
            // A browser's history keeps the pages of a user who logged out.
            Inertia::encryptHistory($this->panel->security->encryptsHistory);
            $response = parent::handle($request, fn (Request $request): Response => $this->failure->answer($request, $next($request)));
        } finally {
            Inertia::swap($host);
        }
        if ($request->hasHeader(Header::INERTIA) && $response instanceof RedirectResponse && ! $this->isHere($request, $response->getTargetUrl())) {
            // The browser follows a redirect within a fetch, which another host's page can't answer.
            $response = Inertia::location($response->getTargetUrl());
        }
        $response->headers->set('Accept-CH', Appearance::HINT);
        $response->setVary(Appearance::HINT, replace: false);

        return $response;
    }

    public function version(Request $request): string
    {
        return $this->version->current();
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
            ...($this->panel->tenant === null || ! $this->panel->tenancy->hasMenu || ! $this->panel->tenancy->hasSwitcher || $request->route('tenant') === null ? [] : ['tenants' => Inertia::optional(fn () => $this->shared->tenants($request))]),
        ];
    }

    private function isHere(Request $request, string $url): bool
    {
        $host = parse_url($url, PHP_URL_HOST);

        return ! is_string($host) || Str::lower($host) === Str::lower($request->getHost());
    }
}
