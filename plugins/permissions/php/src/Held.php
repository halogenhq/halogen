<?php

declare(strict_types=1);

namespace Halogen\Permissions;

/** What a user's roles hold in the panel, with what Spatie gave them directly. */
final readonly class Held
{
    /** @param array<string, mixed> $permissions The permissions' keys, by name. */
    public function __construct(public bool $isSuperAdmin = false, public array $permissions = []) {}

    public function has(string $ability): bool
    {
        return $this->isSuperAdmin || isset($this->permissions[$ability]);
    }
}
