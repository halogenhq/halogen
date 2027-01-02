<?php

declare(strict_types=1);

namespace Halogen\Navigation;

use Halogen\Cluster;
use Halogen\CustomPage;
use Halogen\Http\PageResource;
use Halogen\Http\SafeUrl;
use Halogen\PanelDefinition;
use Halogen\PanelPage;
use Halogen\Resource;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Database\Eloquent\Model;

/**
 * What the panel's sidebar and user menu can't show as they're declared, for the boot check.
 *
 * @internal
 */
final class NavigationProblems
{
    /** @var list<string> */
    private array $problems = [];

    /** @var array<class-string, \Halogen\Resource<Model>|PanelPage> */
    private readonly array $members;

    /** @var array<class-string, \Halogen\Resource<Model>> Those that no item leads to. */
    private readonly array $nested;

    /** @var array<class-string, NavigationItem> By what each stands for. */
    private array $own = [];

    /** @param array<class-string, \Halogen\Resource<Model>> $resources */
    private function __construct(private readonly PanelDefinition $panel, array $resources)
    {
        $this->nested = array_filter($resources, fn (Resource $resource): bool => ! $resource->isPlaced());
        $this->members = array_map(PageResource::declared(...), array_diff_key($resources, $this->nested));
    }

    /**
     * @param  array<class-string, \Halogen\Resource<Model>>  $resources  With the pages.
     * @return list<string>
     */
    public static function of(PanelDefinition $panel, array $resources): array
    {
        $check = new self($panel, $resources);
        array_push($check->problems, ...array_keys(array_filter([
            'topNavigation() moves the navigation that withoutNavigation() takes away. Keep one of them.' => isset($panel->shell['topNavigation'], $panel->shell['withoutNavigation']),
            'topNavigation() shows in the bar that withoutTopbar() takes away. Keep one of them.' => isset($panel->shell['topNavigation'], $panel->shell['withoutTopbar']),
            'withoutNavigation() and withoutTopbar() leave the user menu no place. Keep one of them.' => isset($panel->shell['withoutNavigation'], $panel->shell['withoutTopbar']),
        ])));
        $check->items();
        $check->members();
        $check->menu('userMenuItems()', array_merge([], ...$panel->navigation->userMenu));
        $check->menu('tenantMenuItems()', $panel->tenancy->menuItems);

        return $check->problems;
    }

    private function items(): void
    {
        foreach ($this->panel->navigation->items as $item) {
            $problem = $item->problem();
            if ($problem !== null) {
                $this->problems[] = "navigationItems(): {$problem}";
            }
            $target = $item->target;
            if ($target === null) {
                $this->link("navigationItems(): the item [{$item->label}]", $item->url);
                $this->ability("navigationItems(): the item [{$item->label}]", $item->ability, $item->abilityModel);
                if ($item->parent !== null) {
                    $this->parent("the item [{$item->label}]", null, $item->group === null ? null : NavigationGroup::labelOf($item->group), $item->parent);
                }

                continue;
            }
            $this->ability("navigationItems(): the item of {$target}", $item->ability, $item->abilityModel);
            if (isset($this->own[$target])) {
                $this->problems[] = "navigationItems(): two items are of {$target}. Keep one.";
            }
            $this->own[$target] = $item;
            $cluster = ($this->members[$target] ?? null)?->cluster();
            if ($this->hasValues($target)) {
                $this->problems[] = "navigationItems(): {$target} has a value in its slug, which an item has none of. Lead to it with url() from a column or an action.";
            } elseif (isset($this->nested[$target])) {
                $this->problems[] = "navigationItems(): {$target} is nested, and its list needs a parent record. Lead to it from `recordSubNavigation()`.";
            } elseif ($cluster !== null) {
                $this->problems[] = "navigationItems(): {$target} shows in the cluster {$cluster}. Name the cluster's item.";
            } elseif (! isset($this->members[$target]) && ! in_array($target, $this->clusters(), true)) {
                $this->problems[] = "navigationItems(): the panel has no {$target}. Add it to the panel, or remove the item.";
            }
        }
    }

    private function members(): void
    {
        foreach ($this->members as $class => $member) {
            $cluster = $member->cluster();
            if ($cluster !== null) {
                $taken = array_keys(array_filter([
                    'navigationGroup()' => $member->navigationGroup() !== null,
                    'navigationParentItem()' => $member->navigationParentItem() !== null,
                    'navigationActiveIcon()' => $member->navigationActiveIcon() !== null,
                ]));
                foreach ($taken as $method) {
                    $this->problems[] = "{$class}::{$method} does nothing in the cluster {$cluster}".($method === 'navigationGroup()' ? ', whose own item takes the group.' : '.');
                }

                continue;
            }
            $parent = $this->own[$class]->parent ?? $member->navigationParentItem();
            if ($parent !== null) {
                $this->parent("the item of {$class}", $class, $this->groupOf($class), $parent);
            }
        }
    }

    private function hasValues(string $class): bool
    {
        $member = $this->members[$class] ?? null;

        return $member instanceof CustomPage && str_contains($member->slug(), '{');
    }

    private function parent(string $item, ?string $class, ?string $group, string $parent): void
    {
        $member = $this->members[$parent] ?? null;
        $problem = match (true) {
            $class === $parent => 'is under itself. Choose another parent, or none.',
            $member === null => "is under {$parent}'s, which the panel hasn't. Add it to the panel, or choose another parent.",
            $this->hasValues($parent) => "is under {$parent}'s, which has none: its slug holds a value. Choose another parent.",
            $member->cluster() !== null => "is under {$parent}'s, which shows in the cluster {$member->cluster()}. Choose a parent of the sidebar.",
            $this->groupOf($parent) !== $group => "is under {$parent}'s, which is in another group. Give both one group.",
            ($this->own[$parent]->parent ?? $member->navigationParentItem()) !== null => "is under {$parent}'s, which is under another itself. Choose a parent at the top level.",
            default => null,
        };
        if ($problem !== null) {
            $this->problems[] = "The sidebar: {$item} {$problem}";
        }
    }

    /** @param list<MenuItem> $items */
    private function menu(string $at, array $items): void
    {
        foreach ($items as $item) {
            $problem = $item->problem();
            if ($problem !== null) {
                $this->problems[] = "{$at}: {$problem}";
            }
            $this->link("{$at}: the item [{$item->label}]", $item->url);
            $this->ability("{$at}: the item [{$item->label}]", $item->ability, $item->abilityModel);
        }
    }

    private function link(string $at, mixed $url): void
    {
        if (is_string($url) && ! SafeUrl::isSafe($url)) {
            $this->problems[] = "{$at} leads to [{$url}]: only a relative URL, or one whose scheme is http, https, mailto or tel, can.";
        }
    }

    /** @param class-string<Model>|null $model */
    private function ability(string $at, ?string $ability, ?string $model): void
    {
        $problem = self::ofAbility($at, $ability, $model);
        if ($problem !== null) {
            $this->problems[] = $problem;
        }
    }

    /** @param class-string<Model>|null $model */
    public static function ofAbility(string $at, ?string $ability, ?string $model): ?string
    {
        $gate = app(Gate::class);
        $policy = $model === null ? null : $gate->getPolicyFor($model);
        if ($ability === null || $gate->has($ability) || (is_object($policy) && is_callable([$policy, $ability]))) {
            return null;
        }

        return "{$at} asks for the ability [{$ability}], which ".($model === null ? 'no gate has. Define it with `Gate::define()`.' : "no policy of {$model} and no gate has. Add it to the policy.");
    }

    private function groupOf(string $class): ?string
    {
        $group = $this->own[$class]->group ?? $this->members[$class]->navigationGroup();

        return $group === null ? null : NavigationGroup::labelOf($group);
    }

    /** @return list<class-string<Cluster>> */
    private function clusters(): array
    {
        return array_values(array_filter(array_map(fn (Resource|PanelPage $member): ?string => $member->cluster(), $this->members)));
    }
}
