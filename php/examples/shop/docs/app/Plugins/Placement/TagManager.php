<?php

declare(strict_types=1);

namespace Docs\Plugins\Placement;

// #region extending/build-a-plugin/placement
use Halogen\Cluster;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\Plugin;

final class TagManager implements Plugin
{
    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public private(set) ?string $navigationGroup = null;

    public static function make(): self
    {
        return new self;
    }

    /** @param class-string<Cluster> $cluster */
    public function cluster(string $cluster): self
    {
        $this->cluster = $cluster;

        return $this;
    }

    public function navigationGroup(string $label): self
    {
        $this->navigationGroup = $label;

        return $this;
    }

    public function id(): string
    {
        return 'tag-manager';
    }

    public function schema(): int
    {
        return Panel::SCHEMA;
    }

    public function register(Panel $panel): void
    {
        $guide = NavigationItem::make('Tag guide')->url('https://shop.example/tag-guide');
        $group = $this->cluster === null ? $this->navigationGroup : Cluster::of($this->cluster)->navigationGroup();

        $panel
            ->resources([TagResource::class])
            ->navigationItems([$group === null ? $guide : $guide->group($group)]);
    }
}
// #endregion extending/build-a-plugin/placement
