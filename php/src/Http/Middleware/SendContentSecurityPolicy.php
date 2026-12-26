<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Broadcasting\ReverbServer;
use Halogen\PanelDefinition;
use Halogen\Security\ContentSecurityPolicy;
use Illuminate\Http\Request;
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
        // Laravel draws its page of an exception with styles and scripts that carry no nonce.
        if (config()->boolean('app.debug') && $response->isServerError() && isset($response->exception)) {
            return $response;
        }
        $policy = $this->panel->security->contentSecurityPolicy;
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
