<?php

declare(strict_types=1);

namespace Halogen\Api;

use Illuminate\Http\JsonResponse;

/** @internal */
final class OpenApiController
{
    public function __invoke(OpenApi $api): JsonResponse
    {
        return new JsonResponse($api->document(), headers: ['Cache-Control' => 'private, no-cache'], options: JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
    }
}
