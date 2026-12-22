<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Vite;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final class SendContentSecurityPolicy
{
    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $policy = $this->policy(Vite::useCspNonce());
        $response = $next($request);
        $response->headers->set('Content-Security-Policy', $policy);

        return $response;
    }

    private function policy(string $nonce): string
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
            "connect-src 'self'",
            "object-src 'none'",
            "base-uri 'none'",
            "form-action 'self'",
            "frame-ancestors 'self'",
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
