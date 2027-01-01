<?php

declare(strict_types=1);

namespace Halogen\Events;

use Closure;
use Halogen\Schema\ActivityOriginKind;
use Illuminate\Support\Facades\Context;

/**
 * What acts as the user where it isn't the user on the panel's own pages: an AI client through the MCP server, a script
 * through the HTTP API, the panel's assistant, or another user in an impersonation. The jobs that a request queues have its
 * origin too.
 */
final readonly class Origin
{
    private const string KEY = 'halogen.origin';

    /** @internal */
    public function __construct(
        public ActivityOriginKind $kind,
        /** The name of the app, or of the access token. Null for the panel's assistant. */
        public ?string $client = null,
        /** The ID of the token that the call brought, which is no secret. */
        public ?string $token = null,
        /** The ID of the conversation in which the user approved the assistant's call. */
        public ?string $conversation = null,
        /** The ID of the user who acts as the other in an impersonation. */
        public ?string $impersonator = null,
    ) {}

    /** @internal */
    public static function ofAssistant(string $conversation): self
    {
        return new self(ActivityOriginKind::Assistant, conversation: $conversation);
    }

    /** @internal */
    public static function ofImpersonation(string $impersonator): self
    {
        return new self(ActivityOriginKind::Impersonation, impersonator: $impersonator);
    }

    /** Null for the user on the panel's own pages, and for work that no call started. */
    public static function current(): ?self
    {
        return self::from(Context::getHidden(self::KEY));
    }

    /** @internal As the activity log keeps it. */
    public static function from(mixed $kept): ?self
    {
        $kept = is_array($kept) ? $kept : [];
        $kind = is_string($kept['kind'] ?? null) ? ActivityOriginKind::tryFrom($kept['kind']) : null;
        $text = fn (string $name): ?string => is_string($kept[$name] ?? null) ? $kept[$name] : null;

        return $kind === null ? null : new self($kind, $text('client'), $text('token'), $text('conversation'), $text('impersonator'));
    }

    /**
     * @internal
     *
     * @return array<string, string>
     */
    public function toArray(): array
    {
        return array_filter(['kind' => $this->kind->value, 'client' => $this->client, 'token' => $this->token, 'conversation' => $this->conversation, 'impersonator' => $this->impersonator], is_string(...));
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
        $outer = Context::getHidden(self::KEY);
        Context::addHidden(self::KEY, $this->toArray());
        try {
            return $call();
        } finally {
            $outer === null ? self::end() : Context::addHidden(self::KEY, $outer);
        }
    }

    /** @internal */
    public static function end(): void
    {
        Context::forgetHidden(self::KEY);
    }
}
