<?php

declare(strict_types=1);

namespace Halogen\Api\Middleware;

use Closure;
use Illuminate\Http\Exceptions\PostTooLargeException;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final class LimitBody
{
    private const int MOST = 4 * 1024 * 1024;

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        if ((int) $request->headers->get('Content-Length') > self::MOST || strlen($request->getContent()) > self::MOST) {
            throw new PostTooLargeException('A call\'s body has at most 4 MiB.');
        }

        return $next($request);
    }
}
