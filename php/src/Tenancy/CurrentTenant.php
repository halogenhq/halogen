<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

use Closure;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\Transfers\PanelSession;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Context;
use LogicException;

/**
 * The tenant that the request's URL names, once the panel knows that the user belongs to it, and in a queued job the one of
 * the request that dispatched it.
 */
#[Scoped]
final class CurrentTenant
{
    private const string CONTEXT = 'halogen.tenant';

    private (Model&Tenant)|null $tenant = null;

    private bool $isKnown = false;

    /** Null outside every tenant, such as in a command. */
    public function get(): (Model&Tenant)|null
    {
        if (! $this->isKnown) {
            $this->tenant = self::carried();
            $this->isKnown = true;
        }

        return $this->tenant;
    }

    /** The address of a tenant's home in the panel of the request, or of the panel that the code names. */
    public function url(Model&Tenant $tenant, ?string $panel = null): string
    {
        $definition = match (true) {
            $panel !== null => app(Panels::class)->get($panel),
            app()->bound(PanelDefinition::class) => app(PanelDefinition::class),
            default => throw new LogicException('Outside a panel, name the one that has the tenant: `url($tenant, panel: \'admin\')`.'),
        };

        return $definition->tenantUrl($tenant);
    }

    /** @internal What a row names a panel by, with the tenant's key after it, so that a user has their own in each tenant. */
    public function placeIn(string $panel): string
    {
        $key = $this->get()?->getKey();

        return is_scalar($key) ? "{$panel}/{$key}" : $panel;
    }

    /**
     * Runs code for a tenant, such as in a command, where a resource's `scopedQuery()` reaches the tenant's records:
     *
     *     $tenants->run('admin', $store, fn () => app(CouponResource::class)->scopedQuery()->count())
     *
     * @template TResult
     *
     * @param  string  $panel  The ID of the panel whose tenants they are.
     * @param  Closure(): TResult  $run
     * @return TResult
     */
    public function run(string $panel, Model&Tenant $tenant, Closure $run): mixed
    {
        $definition = app(Panels::class)->get($panel);
        if ($definition->tenant === null || ! $tenant instanceof $definition->tenant) {
            throw new LogicException("The [{$panel}] panel's tenants are ".($definition->tenant ?? 'none').', and this is a '.$tenant::class.'.');
        }

        return app(PanelSession::class)->under($definition, $tenant, $run);
    }

    /** @internal The jobs that the request dispatches carry it. */
    public function set((Model&Tenant)|null $tenant): void
    {
        $this->tenant = $tenant;
        $this->isKnown = true;
        $tenant === null ? Context::forgetHidden(self::CONTEXT) : Context::addHidden(self::CONTEXT, [$tenant::class, $tenant->getKey()]);
    }

    private static function carried(): (Model&Tenant)|null
    {
        $carried = Context::getHidden(self::CONTEXT);
        [$model, $key] = is_array($carried) ? $carried + [null, null] : [null, null];
        if (! is_string($model) || ! is_a($model, Model::class, true) || $key === null) {
            return null;
        }
        $tenant = $model::query()->whereKey($key)->first();

        return $tenant instanceof Tenant ? $tenant : null;
    }
}
