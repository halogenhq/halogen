<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A user revoked a personal access token, theirs or one of the user's whose page they opened, or ended theirs with a password reset. */
final readonly class AccessTokenRevoked
{
    /**
     * @param  string|null  $actor  Null where the application revoked it outside a request.
     * @param  string  $user  Whose token it was.
     * @param  string  $token  Its ID.
     */
    public function __construct(
        public string $panel,
        public ?string $actor,
        public string $user,
        public string $token,
        public string $name,
        public ?string $ip,
    ) {}
}
