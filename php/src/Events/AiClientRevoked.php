<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A user ended an app's access to their account, or to that of the user whose page they opened, and its tokens with it. */
final readonly class AiClientRevoked
{
    /**
     * @param  string  $user  Whom the client acted as.
     * @param  string  $client  Its `client_id`.
     */
    public function __construct(
        public string $panel,
        public ?string $actor,
        public string $user,
        public string $client,
    ) {}
}
