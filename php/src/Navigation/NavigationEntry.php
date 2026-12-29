<?php

declare(strict_types=1);

namespace Halogen\Navigation;

use Closure;
use Halogen\Cluster;
use Halogen\Schema\Absent;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\NavigationItem as Schema;

/**
 * An item that the user sees, before it's sorted and nested.
 *
 * @internal
 */
final readonly class NavigationEntry
{
    /**
     * @param  class-string|null  $target  The resource, the page or the cluster that it leads to.
     * @param  string|null  $group  As the user reads it.
     * @param  class-string|null  $parent
     * @param  (Closure(): (NavigationBadge|null))|null  $badge
     */
    public function __construct(
        public string $label,
        public string $url,
        public string $activePattern,
        public ?string $target = null,
        public Icon|CustomIcon|null $icon = null,
        public Icon|CustomIcon|null $activeIcon = null,
        public ?string $group = null,
        public ?int $sort = null,
        public ?string $parent = null,
        public ?Closure $badge = null,
        public bool $opensInNewTab = false,
    ) {}

    /** @param list<self> $children */
    public function toSchema(array $children = []): Schema
    {
        return new Schema(
            $this->activePattern,
            $this->label,
            $this->url,
            activeIcon: $this->activeIcon ?? Absent::Property,
            children: $children === [] ? Absent::Property : array_map(fn (self $child): Schema => $child->toSchema(), $children),
            icon: $this->icon ?? Absent::Property,
            isCluster: $this->target !== null && is_a($this->target, Cluster::class, true) ?: Absent::Property,
            openUrlInNewTab: $this->opensInNewTab ?: Absent::Property,
            sort: $this->sort ?? Absent::Property,
        );
    }

    /**
     * Those with a sort first, lowest first, and the others in their order.
     *
     * @param  list<self>  $entries
     * @return list<self>
     */
    public static function sorted(array $entries): array
    {
        usort($entries, fn (self $one, self $other): int => [$one->sort === null, $one->sort] <=> [$other->sort === null, $other->sort]);

        return $entries;
    }

    /**
     * @param  list<self>  $entries
     * @return array<string, NavigationBadge> By the URL of their items, without the ones that fail.
     */
    public static function badges(array $entries): array
    {
        $badges = [];
        foreach ($entries as $entry) {
            $badge = $entry->badge === null ? null : rescue($entry->badge);
            if ($badge !== null) {
                $badges[$entry->url] = $badge;
            }
        }

        return $badges;
    }
}
