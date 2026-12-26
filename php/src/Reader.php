<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Support\HasOnceHash;
use Illuminate\Support\Facades\Auth;

/**
 * Who a declaration is for: its labels are in their language, and it may read the user and the tenant.
 *
 * @internal
 */
final readonly class Reader implements HasOnceHash
{
    private function __construct(private string $key) {}

    public static function current(): self
    {
        $user = Auth::hasUser() ? Auth::user() : null;
        $tenant = app(CurrentTenant::class)->get();

        return new self(serialize([app()->getLocale(), $user === null ? null : [$user::class, $user->getAuthIdentifier()], $tenant === null ? null : [$tenant::class, $tenant->getKey()]]));
    }

    /**
     * @template T
     *
     * @param  Closure(): T  $declaration
     * @return T
     */
    public function reads(Closure $declaration): mixed
    {
        return $declaration();
    }

    public function onceHash(): string
    {
        return $this->key;
    }
}
