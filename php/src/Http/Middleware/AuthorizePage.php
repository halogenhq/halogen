<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Keeps each URL of a page to those whom the page's ability lets in, a host's own handlers included.
 *
 * @internal
 */
final readonly class AuthorizePage
{
    public function __construct(private PanelResources $resources, private ResourceAccess $access) {}

    /**
     * @param  Closure(Request): Response  $next
     * @param  class-string  $page
     */
    public function handle(Request $request, Closure $next, string $page): Response
    {
        // A record's page has the record that the URL named by then.
        $bound = $request->route('resource');
        $this->access->authorize($this->resources->get(is_string($bound) ? $bound : $page), 'viewAny');

        return $next($request);
    }
}
