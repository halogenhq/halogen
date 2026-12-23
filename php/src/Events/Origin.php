<?php

declare(strict_types=1);

namespace Halogen\Events;

use Closure;
use Halogen\Schema\ActivityOriginKind;
use Illuminate\Support\Facades\Context;

/**
 * What acts as the user where it isn't the panel's own pages: an AI client through the MCP server, or a script through the
 * HTTP API. The jobs that a call queues have its origin too.
 */
final readonly class Origin
{
    private const string KEY = 'halogen.origin';

    /** @internal */
    public function __construct(
        public ActivityOriginKind $kind,
        /** The name of the app, or of the access token. */
        public string $client,
        /** The ID of the token that the call brought, which is no secret. */
        public string $token,
    ) {}

    /** Null for the panel's own pages, and for work that no call started. */
    public static function current(): ?self
    {
        return self::from(Context::getHidden(self::KEY));
    }

    /** @internal As the activity log keeps it. */
    public static function from(mixed $kept): ?self
    {
        [$kind, $client, $token] = is_array($kept) ? [$kept['kind'] ?? null, $kept['client'] ?? null, $kept['token'] ?? null] : [null, null, null];
        $kind = is_string($kind) ? ActivityOriginKind::tryFrom($kind) : null;

        return $kind !== null && is_string($client) && is_string($token) ? new self($kind, $client, $token) : null;
    }

    /**
     * @internal
     *
     * @return array{kind: string, client: string, token: string}
     */
    public function toArray(): array
    {
        return ['kind' => $this->kind->value, 'client' => $this->client, 'token' => $this->token];
    }

    /**
     * @internal
     *
     * @template TResult
     *
     * @param  Closure(): TResult  $call
     * @return TResult
     */
    public function during(Closure $call): mixed
    {
        Context::addHidden(self::KEY, $this->toArray());
        try {
            return $call();
        } finally {
            Context::forgetHidden(self::KEY);
        }
    }
}
