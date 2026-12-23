<?php

declare(strict_types=1);

namespace Halogen\Http;

use Symfony\Component\HttpFoundation\Response;

/** @internal */
final class Precognition
{
    /** The answer to a live validation, which writes nothing. */
    public static function passed(): Response
    {
        return response()->noContent(headers: ['Precognition' => 'true', 'Precognition-Success' => 'true']);
    }
}
