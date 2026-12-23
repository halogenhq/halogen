<?php

declare(strict_types=1);

namespace Halogen\Events;

/** The panel refused an identity provider's assertion, which someone may have forged, replayed or sent for another user. */
final readonly class AiGrantRefused
{
    /**
     * @param  string  $issuer  As the assertion names it, which nobody verified.
     * @param  string  $client  The `client_id` of the app that sent it.
     */
    public function __construct(public string $panel, public string $issuer, public string $client, public string $reason, public ?string $ip) {}
}
