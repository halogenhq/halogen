<?php

declare(strict_types=1);

namespace Halogen\Navigation;

/** The sidebar that `navigationUsing()` builds for a user: the items without a group, then the groups. */
final class NavigationBuilder
{
    /**
     * @internal
     *
     * @var list<NavigationItem>
     */
    public private(set) array $items = [];

    /**
     * @internal
     *
     * @var list<array{NavigationGroup, list<NavigationItem>}>
     */
    public private(set) array $groups = [];

    /** @param list<NavigationItem> $items Those without a group. */
    public function items(array $items): self
    {
        $this->items = [...$this->items, ...$items];

        return $this;
    }

    /** @param list<NavigationItem> $items */
    public function group(NavigationGroup $group, array $items): self
    {
        $this->groups[] = [$group, $items];

        return $this;
    }

    /**
     * @internal
     *
     * @return list<NavigationItem>
     */
    public function all(): array
    {
        return array_merge($this->items, ...array_column($this->groups, 1));
    }
}
