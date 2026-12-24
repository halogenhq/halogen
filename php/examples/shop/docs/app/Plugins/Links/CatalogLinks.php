<?php

declare(strict_types=1);

namespace Docs\Plugins\Links;

// #region extending/build-a-plugin/reference-1
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Schema\Icon;

final class CatalogLinks implements Plugin
{
    private ?string $group = null;

    public static function make(): self
    {
        return new self;
    }

    public function navigationGroup(string $label): self
    {
        $this->group = $label;

        return $this;
    }

    public function id(): string
    {
        return 'catalog-links';
    }

    public function schema(): int
    {
        return Panel::SCHEMA;
    }

    public function register(Panel $panel): void
    {
        $storefront = NavigationItem::make('Storefront')
            ->url('https://shop.example')
            ->icon(Icon::Store)
            ->openUrlInNewTab();

        $panel->navigationItems([$this->group === null ? $storefront : $storefront->group($this->group)]);
    }
}
// #endregion extending/build-a-plugin/reference-1
