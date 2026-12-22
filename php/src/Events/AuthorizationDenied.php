<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\PanelDefinition;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\Request;

/** A panel refused a user, whom its access ability or a policy denies. */
final readonly class AuthorizationDenied
{
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public string $method,
        public string $path,
    ) {}

    /** @internal */
    public static function of(PanelDefinition $panel, ?Authenticatable $user, Request $request): self
    {
        $actor = $user?->getAuthIdentifier();

        return new self($panel->id, is_int($actor) || is_string($actor) ? $actor : null, $request->method(), $request->path());
    }
}
