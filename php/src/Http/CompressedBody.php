<?php

declare(strict_types=1);

namespace Halogen\Http;

use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class CompressedBody
{
    /**
     * @template T of Response
     *
     * @param  T  $response
     * @return T
     */
    public static function send(Response $response, string $body, string $encoding): Response
    {
        $response->setContent($body);
        $response->headers->set('Content-Encoding', $encoding);
        if (isset($_ENV['VAPOR_SSM_PATH'])) {
            // Vapor answers Lambda in JSON, and asks for base64 by the content type alone.
            $response->headers->set('X-Vapor-Base64-Encode', 'True');
        }

        return $response;
    }
}
