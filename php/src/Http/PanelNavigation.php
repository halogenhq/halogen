<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Action\BoundAction;
use Halogen\Broadcasting\LivePages;
use Halogen\Cluster;
use Halogen\HasNavigationBadge;
use Halogen\I18n\Words;
use Halogen\Icons\IconDrawings;
use Halogen\Navigation\MenuItem;
use Halogen\Navigation\NavigationBuilder;
use Halogen\Navigation\NavigationEntry;
use Halogen\Navigation\NavigationGroup;
use Halogen\Navigation\NavigationItem;
use Halogen\PanelDefinition;
use Halogen\PanelPage;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\Breadcrumb;
use Halogen\Schema\Icon;
use Halogen\Schema\Map;
use Halogen\Schema\MenuItem as MenuItemSchema;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\NavigationGroup as Group;
use Halogen\Schema\SubNavigationItem;
use Halogen\Schema\TenantMenu;
use Halogen\Schema\UserMenu;
use Halogen\Schema\UserMenuPosition;
use Halogen\Support\RecordKey;
use Halogen\Table\Lens;
use Halogen\Tenancy\Tenant;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;
use Inertia\Inertia;
use LogicException;
use Stringable;

/**
 * What the sidebar, a cluster's own navigation and the user menu show the user.
 *
 * @internal
 */
#[Scoped]
final readonly class PanelNavigation
{
    public function __construct(
        private PanelDefinition $panel,
        private PanelResources $resources,
        private ResourceAccess $access,
        private ResourceActions $actions,
        private ActionSchema $actionSchema,
        private RecordValues $values,
        private LivePages $live,
    ) {}

    /** @return list<Group> A guest's holds the lists open to them and the links that need no user. */
    public function groups(?Authenticatable $user): array
    {
        [$entries, $groups] = $this->entries($user);
        $entries = NavigationEntry::sorted($entries);
        $children = [];
        foreach ($entries as $at => $entry) {
            $parent = $entry->parent === null ? null : array_find_key($entries, fn (NavigationEntry $other): bool => $other->target === $entry->parent && $other->parent === null && $other->group === $entry->group);
            if ($parent !== null) {
                $children[$parent][] = $entry;
                unset($entries[$at]);
            }
        }
        /** @var array<string, list<\Halogen\Schema\NavigationItem>> $items */
        $items = array_fill_keys(['', ...array_map(fn (NavigationGroup $group): string => $group->label(), $groups)], []);
        foreach ($entries as $at => $entry) {
            $items[$entry->group ?? ''][] = $entry->toSchema($children[$at] ?? []);
        }
        $declared = array_combine(array_map(fn (NavigationGroup $group): string => $group->label(), $groups), $groups);
        $shown = [];
        foreach (array_filter($items) as $label => $held) {
            $shown[] = $label === ''
                ? new Group($held, iconNodes: IconDrawings::in($held) ?? Absent::Property)
                : ($declared[$label] ?? NavigationGroup::make((string) $label))->toSchema($held);
        }

        return $shown;
    }

    /** Whether an item may have a badge, which asks for no user's. */
    public function hasBadges(Authenticatable $user): bool
    {
        $built = $this->built($user);
        $items = $built?->all() ?? $this->panel->navigation->items;
        $isBadged = fn (?string $target): bool => $target !== null && is_a($target, HasNavigationBadge::class, true);

        return array_any($items, fn (NavigationItem $item): bool => $item->badge !== null || $isBadged($item->target))
            || $built === null && array_any($this->members(), fn (Resource|PanelPage $member): bool => $member instanceof HasNavigationBadge && $member->hasNavigation() && $member->cluster() === null);
    }

    /** @return Map<NavigationBadge> */
    public function badges(Authenticatable $user): Map
    {
        return new Map(NavigationEntry::badges($this->entries($user)[0]));
    }

    /**
     * The other members of the page's cluster that the user may open, and its own.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, mixed>
     */
    public function clusterProps(Resource $resource): array
    {
        $cluster = $resource->cluster();
        if ($cluster === null) {
            return [];
        }
        $entries = $this->inCluster($cluster);
        $active = $this->resources->url($resource instanceof PageResource ? $this->above($resource)[0] ?? $resource : $resource, 'index');
        $followed = array_filter($this->resources->all(), fn (Resource $member): bool => $member->cluster() === $cluster && LivePages::isCounted($member));
        $isBadged = array_any($entries, fn (NavigationEntry $entry): bool => $entry->badge !== null);

        return [
            'subNavigation' => array_merge([], ...array_map(fn (NavigationEntry $entry): array => [
                new SubNavigationItem(
                    $entry->label,
                    $entry->url,
                    $entry->icon ?? Absent::Property,
                    $entry->url === $active ?: Absent::Property,
                ),
                ...($entry->target === null ? [] : $this->lenses($this->resources->get($entry->target), $active)),
            ], $entries)),
            ...($isBadged ? ['subNavigationBadges' => LivePages::live(Inertia::defer(fn (): Map => new Map(NavigationEntry::badges($entries))), $this->live->ofResources($followed))] : []),
        ];
    }

    /**
     * The tabs of a list: its cluster's members with their lenses, or else itself and its own.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, mixed>
     */
    public function listProps(Resource $resource): array
    {
        $props = $this->clusterProps($resource);
        if ($props !== [] || $this->access->lenses($resource) === []) {
            return $props;
        }
        $active = $this->resources->url($resource, 'index');
        $url = $this->resources->url($this->resources->get($resource::class), 'index');

        return ['subNavigation' => [
            new SubNavigationItem($resource->navigationLabel(), $url, $resource->navigationIcon() ?? Absent::Property, $url === $active ?: Absent::Property),
            ...$this->lenses($resource, $active),
        ]];
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<SubNavigationItem>
     */
    private function lenses(Resource $resource, string $active): array
    {
        return array_map(function (Lens $lens) use ($resource, $active): SubNavigationItem {
            $url = $this->resources->url($resource->through($lens), 'index');

            return new SubNavigationItem($lens->shownLabel(), $url, $lens->icon ?? Absent::Property, $url === $active ?: Absent::Property);
        }, $this->access->lenses($resource));
    }

    /**
     * What leads to the resource or the page from above.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @return list<Breadcrumb>
     */
    public function breadcrumbs(Resource $resource): array
    {
        $parents = $resource->parentResource();
        $parent = $resource->parentRecord();
        if ($parents !== null && $parent !== null) {
            return [
                ...$this->breadcrumbs($parents),
                new Breadcrumb($parents->navigationLabel(), $this->resources->url($parents, 'index')),
                new Breadcrumb($this->values->title($parents, $parent) ?? (string) RecordKey::of($parent->getRouteKey()), $parents->hasViewPage() ? $this->resources->url($parents, 'show', $parent) : Absent::Property),
            ];
        }
        if ($resource->lens() !== null) {
            $list = $this->resources->get($resource::class);

            return [...$this->breadcrumbs($list), new Breadcrumb($list->navigationLabel(), $this->resources->url($list, 'index'))];
        }
        $cluster = $resource->cluster();

        return [
            ...($cluster === null ? [] : [new Breadcrumb(($made = Cluster::of($cluster))->breadcrumb(), $this->resources->clusterUrl($made))]),
            ...array_map(fn (PageResource $page): Breadcrumb => new Breadcrumb($page->page->title(), $this->resources->url($page, 'index')), $resource instanceof PageResource ? $this->above($resource) : []),
        ];
    }

    /** @return list<PageResource> The pages before each value of the page's URL that the user may open. */
    private function above(PageResource $resource): array
    {
        $above = [];
        foreach ($resource->hasValues() ? $resource->address()->above() : [] as $path) {
            $page = array_find($this->resources->pages(), fn (PageResource $page): bool => $page->declaredPath() === $path);
            $page = $page?->hasValues() ? rescue(fn (): PageResource => $page->at(request()), report: false) : $page;
            if ($page !== null && $this->access->allows($page, 'viewAny')) {
                $above[] = $page;
            }
        }

        return $above;
    }

    /**
     * The pages of the cluster's members, for its own URL to lead to the first.
     *
     * @param  class-string<Cluster>  $cluster
     * @return list<NavigationEntry>
     */
    public function inCluster(string $cluster): array
    {
        $entries = [];
        foreach ($this->members() as $class => $member) {
            if ($member->cluster() === $cluster && $member->hasNavigation() && $this->opens($class)) {
                $entries[] = $this->entry($class, $member);
            }
        }

        return NavigationEntry::sorted($entries);
    }

    /**
     * Whether the sidebar that the panel builds itself has a place for the resource, for a user whom its policy lets in. A
     * sidebar of the host's has the places that the host chose.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function hasPlace(Resource $resource): bool
    {
        $navigation = $this->panel->navigation;
        $cluster = $resource->cluster();
        if ($navigation->build !== null || isset($this->panel->shell['withoutNavigation']) || ! $resource->isPlaced() || $cluster !== null && ! $resource->hasNavigation()) {
            return false;
        }
        $own = array_find($navigation->items, fn (NavigationItem $item): bool => $item->target === ($cluster ?? $resource::class));

        return $own === null ? $resource->hasNavigation() : $this->access->allowsItem($own);
    }

    public function userMenu(Authenticatable $user): UserMenu
    {
        $menu = $this->panel->navigation;
        $page = $menu->menuActions() === [] ? null : $this->resources->get(PanelActionsPage::class);
        $groups = array_values(array_filter(array_map(
            fn (array $items): array => array_values(array_filter(array_map(fn (MenuItem $item): ?MenuItemSchema => $this->menuItem($page, $item, $user), $items))),
            $menu->userMenu,
        )));

        $profile = $this->pageItem($this->panel->accounts->profile, Icon::User);
        if ($profile !== null) {
            $groups[0] = [$profile, ...$groups[0] ?? []];
        }

        return new UserMenu(
            groups: $groups === [] ? Absent::Property : $groups,
            iconNodes: IconDrawings::in($groups) ?? Absent::Property,
            position: isset($this->panel->shell['withoutTopbar']) ? UserMenuPosition::Sidebar : $menu->userMenuPosition ?? Absent::Property,
        );
    }

    public function tenantMenu(Authenticatable $user, Model&Tenant $tenant): TenantMenu
    {
        $settings = $this->panel->tenancy;
        $page = $settings->menuActions() === [] ? null : $this->resources->get(TenantMenuPage::class);
        $items = array_values(array_filter(array_map(fn (MenuItem $item): ?MenuItemSchema => $this->menuItem($page, $item, $user), $settings->menuItems)));
        $billing = $settings->billing === null ? null : new MenuItemSchema(Catalog::current()->message('tenancy.menu.billing'), icon: Icon::CreditCard, url: $this->panel->tenantUrl($tenant, $settings->billingSlug, isAbsolute: false));
        [$profile, $registration] = [$this->pageItem($settings->profile), $this->pageItem($settings->registration)];

        return new TenantMenu(
            billing: $billing ?? Absent::Property,
            iconNodes: IconDrawings::in($items, $billing, $profile, $registration) ?? Absent::Property,
            items: $items ?: Absent::Property,
            profile: $profile ?? Absent::Property,
            registration: $registration ?? Absent::Property,
            withoutSwitcher: ! $settings->hasSwitcher ?: Absent::Property,
        );
    }

    /** @param class-string<PanelPage>|null $class A page that a menu leads to, for the users whom it lets in. */
    private function pageItem(?string $class, ?Icon $icon = null): ?MenuItemSchema
    {
        if ($class === null || ! $this->opens($class)) {
            return null;
        }
        $page = $this->resources->get($class);
        assert($page instanceof PageResource);

        return new MenuItemSchema($page->page->navigationLabel(), icon: $page->page->navigationIcon() ?? $icon ?? Absent::Property, url: $this->resources->url($page, 'index'));
    }

    /** @param \Halogen\Resource<Model>|null $page What the menu's actions run on. */
    private function menuItem(?Resource $page, MenuItem $item, Authenticatable $user): ?MenuItemSchema
    {
        if (! $this->access->allowsItem($item)) {
            return null;
        }
        if ($item->action === null || $page === null) {
            $url = self::link($item->url, $user, (string) $item->label);

            return $url === null ? null : new MenuItemSchema(
                Words::text((string) $item->label),
                color: $item->color ?? Absent::Property,
                icon: $item->icon ?? Absent::Property,
                openUrlInNewTab: $item->opensInNewTab ?: Absent::Property,
                url: $url,
            );
        }
        $bound = $this->actions->inLayout($page, [$item->action])->all()[0] ?? null;
        if (! $bound instanceof BoundAction || ! $bound->isVisible(null) || $bound->isDisabled(null) || $this->access->answers($page, $bound, null)->denied()) {
            return null;
        }
        $action = $this->actionSchema->one($page, $bound);

        return new MenuItemSchema($action->label, $action, $item->color ?? $action->color, $item->icon ?? $action->icon);
    }

    /** @return array{list<NavigationEntry>, list<NavigationGroup>} */
    private function entries(?Authenticatable $user): array
    {
        $built = $this->built($user);
        if ($built !== null) {
            $entries = array_map(fn (NavigationItem $item): ?NavigationEntry => $this->item($item, $user), $built->items);
            foreach ($built->groups as [$group, $items]) {
                array_push($entries, ...array_map(fn (NavigationItem $item): ?NavigationEntry => $this->item($item, $user, $group->label()), $items));
            }

            return [array_values(array_filter($entries)), array_column($built->groups, 0)];
        }
        $items = $this->panel->navigation->items;
        $own = [];
        foreach ($items as $item) {
            $own += $item->target === null ? [] : [$item->target => $item];
        }
        $entries = $clusters = [];
        foreach ($this->placed() as $class => $member) {
            $cluster = $member->cluster();
            if ($cluster !== null) {
                $entries[] = in_array($cluster, $clusters, true) ? null : (isset($own[$cluster]) ? $this->item($own[$cluster], $user) : $this->clusterEntry($cluster));
                $clusters[] = $cluster;
            } elseif (isset($own[$class])) {
                $entries[] = $this->item($own[$class], $user);
            } elseif ($member->hasNavigation() && $this->opens($class)) {
                $entries[] = $this->entry($class, $member);
            }
        }
        foreach ($items as $item) {
            $entries[] = $item->target === null ? $this->item($item, $user) : null;
        }

        return [array_values(array_filter($entries)), $this->panel->navigation->groups];
    }

    private function built(?Authenticatable $user): ?NavigationBuilder
    {
        $build = $this->panel->navigation->build;

        return $build === null || $user === null ? null : $build(new NavigationBuilder, $user);
    }

    private function item(NavigationItem $item, ?Authenticatable $user, ?string $group = null): ?NavigationEntry
    {
        if (! $this->access->allowsItem($item)) {
            return null;
        }
        $read = $item->badge;
        $badge = $read === null || $user === null ? null : function () use ($read, $user): ?NavigationBadge {
            /** @var NavigationBadge|null */
            return $read($user);
        };
        $group ??= $item->group === null ? null : NavigationGroup::labelOf($item->group);
        if ($item->target === null) {
            $url = self::link($item->url, $user, (string) $item->label);

            // Exact, since a URL such as `/` starts every other. The browser compares it with the page's path.
            return $url === null ? null : new NavigationEntry(Words::text((string) $item->label), $url, Str::chopStart($url, request()->getSchemeAndHttpHost()), null,
                $item->icon, $item->activeIcon, $group, $item->sort, $item->parent, $badge, $item->opensInNewTab);
        }
        $shown = is_a($item->target, Cluster::class, true) ? $this->clusterEntry($item->target) : null;
        if ($shown === null && ! is_a($item->target, Cluster::class, true)) {
            $resource = $this->resources->get($item->target);
            $shown = $this->opens($item->target) ? $this->entry($item->target, PageResource::declared($resource)) : null;
        }

        return $shown === null ? null : new NavigationEntry(
            $shown->label,
            $shown->url,
            $shown->activePattern,
            $shown->target,
            $item->icon ?? $shown->icon,
            $item->activeIcon ?? $shown->activeIcon,
            $group ?? ($this->panel->navigation->build === null ? $shown->group : null),
            $item->sort ?? $shown->sort,
            $item->parent ?? $shown->parent,
            $badge ?? $shown->badge,
            $item->opensInNewTab,
        );
    }

    /**
     * @param  class-string  $class
     * @param  \Halogen\Resource<Model>|PanelPage  $member
     */
    private function entry(string $class, Resource|PanelPage $member): NavigationEntry
    {
        $url = $this->resources->url($this->resources->get($class), 'index');
        $group = $member->navigationGroup();

        return new NavigationEntry(
            $member->navigationLabel(),
            $url,
            "{$url}*",
            $class,
            $member->navigationIcon(),
            $member->navigationActiveIcon(),
            $group === null ? null : NavigationGroup::labelOf($group),
            $member->navigationSort(),
            $member->navigationParentItem(),
            $member instanceof HasNavigationBadge ? $member->navigationBadge(...) : null,
        );
    }

    /**
     * Shows to those who may open one of its members.
     *
     * @param  class-string<Cluster>  $class
     */
    private function clusterEntry(string $class): ?NavigationEntry
    {
        if ($this->inCluster($class) === []) {
            return null;
        }
        $cluster = Cluster::of($class);
        $url = $this->resources->clusterUrl($cluster);
        $group = $cluster->navigationGroup();

        return new NavigationEntry($cluster->navigationLabel(), $url, "{$url}*", $class, $cluster->navigationIcon(), null,
            $group === null ? null : NavigationGroup::labelOf($group), $cluster->navigationSort());
    }

    private function opens(string $class): bool
    {
        return $this->access->allows($this->resources->get($class), 'viewAny');
    }

    /**
     * The resources outside a cluster, then the pages and the clusters in the order that the panel added each page and each
     * cluster's first member.
     *
     * @return array<class-string, \Halogen\Resource<Model>|PanelPage>
     */
    private function placed(): array
    {
        $members = $this->members();
        $placed = array_filter($members, fn (Resource|PanelPage $member): bool => $member instanceof Resource && $member->cluster() === null);
        foreach ($this->panel->members as $class) {
            if (isset($members[$class])) {
                $placed[$class] = $members[$class];
            }
        }

        return $placed;
    }

    /** @return array<class-string, \Halogen\Resource<Model>|PanelPage> The resources, then the pages. A nested one is reached from its parent. */
    private function members(): array
    {
        $resources = array_filter($this->resources->all(), fn (Resource $resource): bool => $resource->isPlaced());
        $pages = array_diff_key(array_filter($this->resources->pages(), fn (PageResource $page): bool => ! $page->hasValues()), array_flip(array_filter([$this->panel->accounts->profile, $this->panel->tenancy->registration, $this->panel->tenancy->profile])));

        return array_map(PageResource::declared(...), [...$resources, ...$pages]);
    }

    private static function link(string|Closure|null $url, ?Authenticatable $user, string $label): ?string
    {
        // A closure takes the user, whom a guest isn't.
        $url = $url instanceof Closure ? ($user === null ? null : $url($user)) : $url;
        $url = $url instanceof Stringable ? (string) $url : $url;
        if ($url === null || $url === '') {
            return null;
        }
        if (! is_string($url) || ! SafeUrl::isSafe($url)) {
            throw new LogicException("The item [{$label}] can lead only to a relative URL, or to one whose scheme is http, https, mailto or tel.");
        }

        return $url;
    }
}
