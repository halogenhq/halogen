<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Refuses a form of more fields than PHP's `max_input_vars` reads. PHP drops the rest without a word, and a save would
 * take what is left for the whole.
 *
 * @internal
 */
final class RefuseCutForm
{
    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $max = (int) ini_get('max_input_vars');
        if (! $request->isMethodSafe() && ! $request->isJson()) {
            $fields = 0;
            $sent = $request->request->all();
            array_walk_recursive($sent, function () use (&$fields): void {
                $fields++;
            });
            $isUrlEncoded = $request->getContentTypeFormat() === 'form' && ! str_starts_with((string) $request->headers->get('Content-Type'), 'multipart/');
            // PHP keeps no body of a multipart form, so one that is full may be one that was cut.
            $isCut = $isUrlEncoded ? $fields > $max || substr_count($request->getContent(), '&') >= $max : $fields >= $max;
            abort_if($isCut, 413);
        }

        return $next($request);
    }
}
