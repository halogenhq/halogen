<?php

declare(strict_types=1);

namespace Halogen\Webhooks\Tests;

use Halogen\Tenancy\HasTenants;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Foundation\Auth\User;
use Illuminate\Support\Collection;

/**
 * Whom the application lets see the webhooks and change them, or not.
 *
 * @property bool $sees
 * @property bool $manages
 *
 * @implements HasTenants<Publication>
 */
final class Member extends User implements HasTenants
{
    protected $guarded = [];

    public static function who(bool $sees, bool $manages): self
    {
        return new self(['id' => $manages ? 1 : ($sees ? 2 : 3), 'sees' => $sees, 'manages' => $manages]);
    }

    /** @return Collection<int, Publication> */
    public function panelTenants(): Collection
    {
        return Publication::query()->get();
    }

    public function canAccessTenant(Model $tenant): bool
    {
        return true;
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['sees' => 'boolean', 'manages' => 'boolean'];
    }
}
