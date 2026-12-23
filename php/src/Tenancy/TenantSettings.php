<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

use Halogen\Action\Item;
use Halogen\Action\PageAction;
use Halogen\FormPage;
use Halogen\Navigation\MenuItem;
use Halogen\Support\RecordKey;
use Illuminate\Database\Eloquent\Model;

/**
 * What a panel says of its tenants, beside their model.
 *
 * @internal
 */
final class TenantSettings
{
    public const string NAMED = 'in_tenant';

    /** The column that a tenant's URL has, in place of its route key. */
    public ?string $slugAttribute = null;

    public ?string $routePrefix = null;

    /** The host of each tenant, with `{tenant}` for one of its labels. */
    public ?string $domain = null;

    /** @var list<string> */
    public array $middleware = [];

    /** @var list<MenuItem> */
    public array $menuItems = [];

    public bool $hasMenu = true;

    public bool $hasSwitcher = true;

    /** @var class-string<FormPage<*>>|null */
    public ?string $registration = null;

    /** @var class-string<FormPage<*>>|null */
    public ?string $profile = null;

    /** @var class-string<BillingProvider<*>>|null */
    public ?string $billing = null;

    public string $billingSlug = 'billing';

    public bool $requiresSubscription = false;

    /** @var list<string> The setters that only a panel with tenants has a use for. */
    public array $sets = [];

    /** What a tenant's URLs hold for it. */
    public function keyOf(Model $tenant): string
    {
        return (string) RecordKey::of($this->slugAttribute === null ? $tenant->getRouteKey() : $tenant->getAttribute($this->slugAttribute));
    }

    /** The first segments of a tenant's pages under the panel's path, which its own host has none of. */
    public function path(string $key): string
    {
        return $this->domain !== null ? '' : '/'.($this->routePrefix === null ? '' : "{$this->routePrefix}/").$key;
    }

    /**
     * What a URL that a notification runs says of its tenant. Where each has a host of its own, the bell may be on another's,
     * whose page can't post to it.
     *
     * @return array<string, string>
     */
    public function named(?string $key): array
    {
        return $this->domain === null || $key === null ? [] : [self::NAMED => $key];
    }

    /** A tenant whose key is no label of a host, in the lowercase that a browser sends, has no address of its own. */
    public function hasAddress(Model $tenant): bool
    {
        $key = $this->keyOf($tenant);

        return $this->domain === null || self::isHostLabel($key) && $key === strtolower($key);
    }

    /** @return list<Item|class-string<PageAction<*>>> */
    public function menuActions(): array
    {
        return array_values(array_filter(array_map(fn (MenuItem $item): mixed => $item->action, $this->menuItems)));
    }

    public static function isHostLabel(string $label): bool
    {
        return preg_match('/^[A-Za-z0-9_-]+$/D', $label) === 1;
    }

    public static function isHost(string $host): bool
    {
        return array_all(explode('.', $host), self::isHostLabel(...));
    }
}
