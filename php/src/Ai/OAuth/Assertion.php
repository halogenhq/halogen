<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Halogen\Ai\Grant;

/**
 * An identity provider's assertion that passed every check.
 *
 * @internal
 */
final readonly class Assertion
{
    /** @param string|null $email The user's address, where the provider says that it verified it. */
    public function __construct(public string $issuer, public ?string $tenant, public string $subject, public ?string $email, public Grant $grant) {}
}
