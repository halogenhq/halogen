<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Broadcasting\ReverbServer;
use Halogen\Http\DevServer;
use Halogen\PanelDefinition;
use Halogen\Security\ContentSecurityPolicy;
use Halogen\Security\Directive;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\App;
use Illuminate\Support\Facades\Vite;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class SendContentSecurityPolicy
{
    public function __construct(private PanelDefinition $panel) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $nonce = Vite::useCspNonce();
        $response = $next($request);
        $isDebugged = config()->boolean('app.debug');
        // Laravel's page of an error has no nonce on its style and script.
        if ($isDebugged && $response->isServerError() && isset($response->exception)) {
            return $response;
        }
        $policy = $this->panel->security->contentSecurityPolicy;
        // Inertia shows that page in a frame, which takes the policy of the page around it.
        if ($isDebugged && App::environment('local')) {
            $policy = $policy->reportOnly();
        }
        // The socket of Vite's client. A policy can't name `[::1]`, which Vite may listen on.
        if (($devServer = DevServer::url()) !== null) {
            $policy = $policy->allow(Directive::ConnectSrc, [str_starts_with($devServer, 'https:') ? 'wss:' : 'ws:']);
        }
        $reportUrl = $policy->reportUrl($this->panel->url('csp-reports'));
        // Beside the one of a page that forbids more, whose browser follows both.
        $response->headers->set($policy->headerName(), $policy->header($nonce, $this->assetOrigin(), ReverbServer::of($this->panel)?->origin(), $reportUrl), false);
        if ($reportUrl !== null) {
            $response->headers->set('Reporting-Endpoints', ContentSecurityPolicy::REPORT_GROUP."=\"{$reportUrl}\"", false);
        }

        return $response;
    }

    // The bundle's stylesheets and fonts come from the CDN that `ASSET_URL` names.
    private function assetOrigin(): ?string
    {
        $url = config('app.asset_url');
        $parts = is_string($url) ? parse_url($url) : false;
        if (! is_array($parts) || ! isset($parts['host'])) {
            return null;
        }

        return (isset($parts['scheme']) ? "{$parts['scheme']}://" : '').$parts['host'].(isset($parts['port']) ? ":{$parts['port']}" : '');
    }
}
