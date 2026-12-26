<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Halogen\Schema\DropdownPlacement;

/** Actions behind one trigger. A group in a group is a section of its menu. */
final class ActionGroup extends Trigger implements Item
{
    public private(set) ?DropdownPlacement $dropdownPlacement = null;

    public private(set) ?int $maxHeight = null;

    public private(set) bool $isButtonGroup = false;

    /** @param list<Item|class-string<HasDefinition<*, *>>> $items */
    private function __construct(public private(set) array $items) {}

    /** @param list<Item|class-string<HasDefinition<*, *>>> $items */
    public static function make(array $items): self
    {
        return new self($items);
    }

    /**
     * Those of the class among the items and in their groups.
     *
     * @internal
     *
     * @template TItem of object
     *
     * @param  array<mixed>  $items
     * @param  class-string<TItem>  $class
     * @return list<TItem>
     */
    public static function within(array $items, string $class): array
    {
        return array_merge([], ...array_values(array_map(fn (mixed $item): array => match (true) {
            $item instanceof self => self::within($item->items, $class),
            $item instanceof $class => [$item],
            default => [],
        }, $items)));
    }

    /**
     * The items that pass, each group with its own that do. A group that none of them passes goes too.
     *
     * @internal
     *
     * @template TItem of Item|class-string<HasDefinition<*, *>>
     *
     * @param  list<TItem>  $items
     * @param  Closure(Item|class-string<HasDefinition<*, *>>): bool  $passes
     * @return list<TItem>
     */
    public static function filter(array $items, Closure $passes): array
    {
        $kept = [];
        foreach ($items as $item) {
            if (! $item instanceof self) {
                $passes($item) && $kept[] = $item;

                continue;
            }
            $group = clone $item;
            $group->items = self::filter($item->items, $passes);
            $group->items === [] || $kept[] = $group;
        }

        return $kept;
    }

    public function dropdownPlacement(DropdownPlacement $placement): self
    {
        $this->dropdownPlacement = $placement;

        return $this;
    }

    /** How tall the menu grows, in pixels, before it scrolls. */
    public function maxHeight(int $pixels): self
    {
        $this->maxHeight = $pixels;

        return $this;
    }

    /** Shows the actions as a row of joined buttons rather than in a menu. */
    public function buttonGroup(): self
    {
        $this->isButtonGroup = true;

        return $this;
    }
}
