<?php

declare(strict_types=1);

namespace Halogen\Settings;

use Halogen\Tenancy\CurrentTenant;

/**
 * Gives each of the panel's tenants a group of its own, `<name>-<the tenant's key>`, which starts from the properties'
 * defaults:
 *
 *     final class PaymentSettings extends Settings implements Input
 *     {
 *         use PerTenant;
 *
 *         public string $provider = 'stripe';
 *
 *         protected static function name(): string { return 'payments'; }
 *     }
 */
trait PerTenant
{
    abstract protected static function name(): string;

    /** Outside a tenant, the name alone, since a settings migration asks each class for its group. Nothing reads or saves it. */
    public static function group(): string
    {
        return static::name().self::ofTenant();
    }

    public static function cacheKey(): string
    {
        return static::class.self::ofTenant();
    }

    private static function ofTenant(): string
    {
        $tenant = app(CurrentTenant::class)->get();

        return $tenant === null ? '' : "-{$tenant->getKey()}";
    }
}
