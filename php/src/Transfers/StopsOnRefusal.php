<?php

declare(strict_types=1);

namespace Halogen\Transfers;

use Closure;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\ModelNotFoundException;
use Illuminate\Queue\InteractsWithQueue;
use Illuminate\Validation\ValidationException;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;

/**
 * A job of a transfer. What the panel refuses once, it refuses on each try.
 *
 * @internal
 */
trait StopsOnRefusal
{
    use InteractsWithQueue;

    /** @param Closure(): void $run */
    private function attempt(Closure $run): void
    {
        try {
            $run();
        } catch (AuthorizationException|ValidationException|ModelNotFoundException|HttpExceptionInterface $refusal) {
            $this->fail($refusal);
        }
    }
}
