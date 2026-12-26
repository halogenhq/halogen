<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;
use Throwable;

/**
 * What a failing assertion says of the exception behind an answer.
 *
 * @internal
 */
final class FailureCause
{
    /**
     * The one that the answer renders, or else the last that the application logged, since a write that failed leads back
     * to its page.
     *
     * @param  TestResponse<Response>  $response
     */
    public static function in(TestResponse $response): ?Throwable
    {
        $rendered = $response->baseResponse->exception ?? null;
        $logged = $response->exceptions->last();

        return $rendered instanceof Throwable ? $rendered : ($logged instanceof Throwable ? $logged : null);
    }

    /** @param TestResponse<Response> $response */
    public static function of(TestResponse $response): string
    {
        return self::told(self::in($response));
    }

    public static function told(?Throwable $exception): string
    {
        return $exception === null ? '' : "\n\nThe last exception of the application:\n\n{$exception}\n";
    }
}
