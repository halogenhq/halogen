<?php

declare(strict_types=1);

namespace Halogen\Events;

/** A user granted an app scopes that their earlier consent left out. */
final readonly class AiScopeElevated
{
    /**
     * @param  string  $client  Its `client_id`.
     * @param  string  $name  What the app calls itself.
     * @param  list<string>  $added  The scopes that it gained.
     * @param  list<string>|null  $tenants  Where it gained them.
     */
    public function __construct(
        public string $panel,
        public string $actor,
        public string $client,
        public string $name,
        public array $added,
        public ?array $tenants,
        public ?string $ip,
    ) {}
}
