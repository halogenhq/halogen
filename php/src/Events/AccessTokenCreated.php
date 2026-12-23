<?php

declare(strict_types=1);

namespace Halogen\Events;

use DateTimeInterface;

/** A user made a personal access token. It never holds the token's plain text. */
final readonly class AccessTokenCreated
{
    /**
     * @param  string  $actor  The user, whose token it is.
     * @param  string  $token  Its ID.
     * @param  list<string>  $abilities  Such as `read` or `read:posts`.
     * @param  list<string>|null  $tenants  Their keys, or null for each that the user belongs to.
     */
    public function __construct(
        public string $panel,
        public string $actor,
        public string $token,
        public string $name,
        public array $abilities,
        public ?array $tenants,
        public DateTimeInterface $expiresAt,
        public ?string $ip,
    ) {}
}
