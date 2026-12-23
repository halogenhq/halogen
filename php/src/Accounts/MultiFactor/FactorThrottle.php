<?php

declare(strict_types=1);

namespace Halogen\Accounts\MultiFactor;

use Halogen\Accounts\AccountThrottle;
use Illuminate\Contracts\Auth\Authenticatable;
use Symfony\Component\HttpKernel\Exception\TooManyRequestsHttpException;

/**
 * Counts what a user answers to a challenge or a set-up, whatever the network, before it's checked, so that several at once
 * can't all pass.
 *
 * @internal
 */
final readonly class FactorThrottle
{
    private const int PER_MINUTE = 5;

    public function __construct(private AccountThrottle $throttle) {}

    /** @throws TooManyRequestsHttpException */
    public function count(Authenticatable $user): void
    {
        $id = $user->getAuthIdentifier();
        $wait = $this->throttle->hit('multi-factor-authentication', is_scalar($id) ? (string) $id : '', self::PER_MINUTE);
        if ($wait !== null) {
            throw new TooManyRequestsHttpException($wait);
        }
    }
}
