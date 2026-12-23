<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Schema\Absent;
use Halogen\Schema\Auth;
use Halogen\Schema\CreatableResource;
use Halogen\Schema\Density;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationGroup;
use Halogen\Schema\NavigationItem;
use Halogen\Schema\Panel;
use Halogen\Schema\PanelTenant;
use Halogen\Schema\PanelUser;
use Halogen\Schema\Sidebar;
use Halogen\Schema\TenantItem;
use Halogen\Schema\TenantMenu;
use Halogen\Support\RecordKey;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Membership;
use Halogen\Tenancy\Tenant;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Routing\Route;
use Illuminate\Support\Facades\Auth as Guard;
use Illuminate\Support\Str;

/**
 * The props of every page.
 *
 * @internal
 */
final readonly class SharedPanel
{
    public function __construct(
        private PanelDefinition $panel,
        private PanelResources $resources,
        private PanelAccess $access,
        private ResourceAccess $resourceAccess,
        private CurrentTenant $tenant,
        private Membership $membership,
    ) {}

    public function auth(): Auth
    {
        $user = Guard::user();

        return new Auth($user === null ? null : $this->user($user));
    }

    public function panel(Request $request): Panel
    {
        $catalog = Catalog::current();
        $user = Guard::user();
        $menu = $this->access->admits($user) ? $this->menu() : [];

        return new Panel(
            brandName: $this->panel->brandName ?? config()->string('app.name'),
            catalogUrl: self::catalogUrl($this->panel, $catalog),
            density: Density::Comfortable,
            formattingLocale: $catalog->locale,
            locale: $catalog->locale,
            loginField: 'email',
            path: $this->path(),
            sidebar: new Sidebar(isCollapsed: $request->cookie('sidebar_state') === 'false' ? true : Absent::Property),
            timezone: config()->string('app.timezone'),
            loginUrl: $user === null ? $this->panel->url('login') : Absent::Property,
            creatableResources: $menu === [] ? Absent::Property : $this->creatable(),
            navigation: $menu === [] ? Absent::Property : [new NavigationGroup($menu)],
            tenant: $this->panel->tenant === null ? Absent::Property : $this->tenant(),
        );
    }

    /**
     * The user's other tenants, each with the page that the user is on, up to the record that only this tenant has.
     *
     * @return list<TenantItem>
     */
    public function tenants(Request $request): array
    {
        [$current, $user, $route] = [$this->tenant->get(), Guard::user(), $request->route()];
        if ($current === null || $user === null || ! $route instanceof Route) {
            return [];
        }
        $page = Str::before(Str::after($route->uri().'/', '{tenant}'), '/{');

        return array_values($this->membership->tenants($user)
            ->reject(fn (Model&Tenant $tenant): bool => $tenant->is($current))
            ->map(fn (Model&Tenant $tenant): TenantItem => new TenantItem($tenant->tenantName(), rtrim($this->path($tenant).$page, '/')))
            ->all());
    }

    private function tenant(): ?PanelTenant
    {
        $tenant = $this->tenant->get();

        return $tenant === null ? null : new PanelTenant($tenant->tenantName(), $this->path(), menu: new TenantMenu);
    }

    private function path((Model&Tenant)|null $tenant = null): string
    {
        $tenant ??= $this->tenant->get();
        $path = rtrim("/{$this->panel->path}", '/');

        return $tenant === null ? $path : $path.'/'.rawurlencode((string) RecordKey::of($tenant->getRouteKey()));
    }

    /** @return list<NavigationItem> */
    private function menu(): array
    {
        if ($this->panel->tenant !== null && $this->tenant->get() === null) {
            return [];
        }
        $home = $this->path() ?: '/';
        $menu = [new NavigationItem($home, Catalog::current()->message('pages.dashboard.title'), $home, icon: Icon::LayoutDashboard)];
        foreach ($this->resources->all() as $resource) {
            if ($this->resourceAccess->allows($resource, 'viewAny')) {
                $url = $this->resources->url($resource, 'index');
                $menu[] = new NavigationItem("{$url}*", $resource->navigationLabel(), $url);
            }
        }

        return $menu;
    }

    /** @return list<CreatableResource> */
    private function creatable(): array
    {
        $creatable = [];
        foreach ($this->resources->all() as $resource) {
            if ($this->resourceAccess->allows($resource, 'create')) {
                $creatable[] = new CreatableResource($resource->modelLabel(), $this->resources->url($resource, 'create'));
            }
        }

        return $creatable;
    }

    private function user(Authenticatable $user): PanelUser
    {
        $id = RecordKey::of($user->getAuthIdentifier());
        $attribute = fn (string $name): ?string => $user instanceof Model && is_string($value = $user->getAttribute($name)) ? $value : null;

        return new PanelUser(
            avatarUrl: null,
            email: $attribute('email'),
            id: $id,
            name: $attribute('name') ?? $attribute('email') ?? (string) $id,
        );
    }

    public static function catalogUrl(PanelDefinition $panel, Catalog $catalog): string
    {
        return route("halogen.{$panel->id}.lang", ['file' => "{$catalog->locale}.js", 'id' => StaticFile::hash($catalog->module())], absolute: false);
    }
}
