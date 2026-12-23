<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Illuminate\Contracts\Auth\Authenticatable;

/** Who is asked for a second factor, and where. */
final readonly class MultiFactorChallenge
{
    /**
     * @param  string  $panel  The panel's ID.
     * @param  string  $session  What tells the browser's session from any other.
     */
    public function __construct(public Authenticatable $user, public string $panel, public string $session) {}

    /** A cache key that no other user, panel or browser shares, for what a provider keeps until the answer. */
    public function key(string $name): string
    {
        $id = $this->user->getAuthIdentifier();

        return "halogen-{$name}:".hash('sha256', json_encode([$this->panel, $this->user::class, is_scalar($id) ? (string) $id : '', $this->session], JSON_THROW_ON_ERROR));
    }
}
