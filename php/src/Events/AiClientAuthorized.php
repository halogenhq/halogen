<?php

declare(strict_types=1);

namespace Halogen\Events;

/** An app gained access to a user's account, which the user allowed or their organization's identity provider granted. */
final readonly class AiClientAuthorized
{
    /**
     * @param  string  $actor  The user whom the client acts as.
     * @param  string  $client  Its `client_id`, such as its metadata document's URL.
     * @param  string  $name  What the app calls itself.
     * @param  list<string>  $abilities  Such as `read` or `read:posts`.
     * @param  list<string>|null  $tenants  Their keys, or null for each that the user belongs to.
     * @param  string|null  $issuer  The identity provider, or null for the user's own consent.
     */
    public function __construct(
        public string $panel,
        public string $actor,
        public string $client,
        public string $name,
        public array $abilities,
        public ?array $tenants,
        public ?string $issuer,
        public ?string $ip,
    ) {}
}
