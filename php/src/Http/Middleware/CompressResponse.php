<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\CompressedBody;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\BinaryFileResponse;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpFoundation\StreamedResponse;

/**
 * Sends the panel's documents compressed, so that a server that compresses nothing itself serves them as small.
 *
 * @internal
 */
final readonly class CompressResponse
{
    // Below it the compression saves no packet.
    private const int SMALLEST = 1024;

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $response = $next($request);
        // Debugbar and Telescope read the answer, and can't read a compressed one.
        if (config()->boolean('app.debug') || $response instanceof StreamedResponse || $response instanceof BinaryFileResponse || $response->headers->has('Content-Encoding')
            || preg_match('#^(text/html|application/json)\b#', (string) $response->headers->get('Content-Type')) !== 1) {
            return $response;
        }
        $response->setVary('Accept-Encoding', replace: false);
        $body = (string) $response->getContent();
        if (strlen($body) < self::SMALLEST || ! in_array('gzip', $request->getEncodings(), true) || filter_var(ini_get('zlib.output_compression'), FILTER_VALIDATE_BOOL)) {
            return $response;
        }
        $compressed = gzencode($body);
        if ($compressed !== false) {
            CompressedBody::send($response, $compressed, 'gzip');
            $response->headers->remove('Content-Length');
        }

        return $response;
    }
}
