<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Halogen\Ai\Grant;
use LogicException;

/**
 * A row that keeps what a client may do.
 *
 * @internal
 *
 * @property list<string> $abilities
 * @property list<string>|null $tenants
 */
trait HoldsGrant
{
    public function grant(): Grant
    {
        return Grant::parse($this->abilities, $this->tenants) ?? throw new LogicException("The row [{$this->id}] of [{$this->table}] holds a grant that isn't Halogen's.");
    }

    public function user(): UserKey
    {
        return new UserKey($this->user_type, (string) $this->user_id);
    }

    /** @return array{abilities: list<string>, tenants: list<string>|null} */
    public static function columns(Grant $grant): array
    {
        return ['abilities' => $grant->abilities(), 'tenants' => $grant->tenants];
    }
}
