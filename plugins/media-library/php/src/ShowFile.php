<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\StreamedResponse;

/** Streams a private media whose disk signs no URL: a conversion that exists, or the original of an image that a browser draws. */
final class ShowFile
{
    public function __invoke(Request $request, string $media, string $conversion = ''): StreamedResponse
    {
        $found = Files::model()::query()->whereKey($media)->firstOrFail();
        abort_unless($conversion === '' ? Files::isDrawable($found) : $found->hasGeneratedConversion($conversion), 404);

        $response = $found->toInlineResponse($request, $conversion);
        $response->headers->set('X-Content-Type-Options', 'nosniff');

        return $response;
    }
}
