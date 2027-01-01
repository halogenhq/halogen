<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Tenancy\CurrentTenant;
use Illuminate\Database\Eloquent\Model;

/** How a webhook names its tenant, as in `Publication:3`. */
final class Tenants
{
    public static function current(): ?string
    {
        $tenant = app(CurrentTenant::class)->get();

        return $tenant === null ? null : self::nameOf($tenant);
    }

    public static function nameOf(Model $tenant): string
    {
        $key = $tenant->getKey();

        return class_basename($tenant).':'.(is_scalar($key) ? $key : '');
    }
}
