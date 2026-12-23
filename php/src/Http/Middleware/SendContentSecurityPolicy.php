<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Broadcasting\ReverbServer;
use Halogen\PanelDefinition;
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
        $response->headers->set('Content-Security-Policy', $this->policy($nonce, $response->headers->get('X-Frame-Options') === 'DENY'));

        return $response;
    }

    private function policy(string $nonce, bool $isUnframed): string
    {
        $assets = $this->assetOrigin();
        $styles = "'self' 'nonce-{$nonce}'{$assets}";

        return implode('; ', [
            "default-src 'self'",
            "script-src 'nonce-{$nonce}' 'strict-dynamic'",
            "style-src {$styles}",
            "style-src-elem {$styles}",
            "style-src-attr 'unsafe-inline'",
            "img-src 'self' data: blob:",
            "font-src 'self'{$assets}",
            rtrim("connect-src 'self' ".ReverbServer::of($this->panel)?->origin()),
            "object-src 'none'",
            "base-uri 'none'",
            "form-action 'self'",
            $isUnframed ? "frame-ancestors 'none'" : "frame-ancestors 'self'",
        ]);
    }

    // The bundle's stylesheets and fonts come from the CDN that `ASSET_URL` names.
    private function assetOrigin(): string
    {
        $url = config('app.asset_url');
        $parts = is_string($url) ? parse_url($url) : false;
        if (! is_array($parts) || ! isset($parts['host'])) {
            return '';
        }

        return ' '.(isset($parts['scheme']) ? "{$parts['scheme']}://" : '').$parts['host'].(isset($parts['port']) ? ":{$parts['port']}" : '');
    }
}
