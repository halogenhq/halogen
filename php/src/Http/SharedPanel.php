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
use Halogen\Schema\PanelUser;
use Halogen\Schema\Sidebar;
use Halogen\Support\RecordKey;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth as Guard;

/**
 * The props of every page.
 *
 * @internal
 */
final readonly class SharedPanel
{
    public function __construct(private PanelDefinition $panel, private PanelResources $resources, private PanelAccess $access, private ResourceAccess $resourceAccess) {}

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
            path: rtrim("/{$this->panel->path}", '/'),
            sidebar: new Sidebar(isCollapsed: $request->cookie('sidebar_state') === 'false' ? true : Absent::Property),
            timezone: config()->string('app.timezone'),
            loginUrl: $user === null ? $this->panel->url('login') : Absent::Property,
            creatableResources: $menu === [] ? Absent::Property : $this->creatable(),
            navigation: $menu === [] ? Absent::Property : [new NavigationGroup($menu)],
        );
    }

    /** @return list<NavigationItem> */
    private function menu(): array
    {
        $home = rtrim("/{$this->panel->path}", '/').'/';
        $menu = [new NavigationItem(rtrim($home, '/') ?: '/', Catalog::current()->message('pages.dashboard.title'), rtrim($home, '/') ?: '/', icon: Icon::LayoutDashboard)];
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
        return route("halogen.{$panel->id}.lang", ['locale' => $catalog->locale, 'id' => StaticFile::hash($catalog->module())], absolute: false);
    }
}
