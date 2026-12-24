<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A user ended an app's access to their account, or to that of the user whose page they opened, and its tokens with it, or did so with a password reset. */
final readonly class AiClientRevoked
{
    /**
     * @param  string  $user  Whom the client acted as.
     * @param  string  $client  Its `client_id`.
     * @param  string  $name  What the app calls itself.
     */
    public function __construct(
        public string $panel,
        public ?string $actor,
        public string $user,
        public string $client,
        public string $name,
        public ?string $ip,
    ) {}
}
