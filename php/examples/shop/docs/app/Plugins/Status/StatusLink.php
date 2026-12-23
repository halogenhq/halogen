<?php

declare(strict_types=1);

namespace Docs\Plugins\Status;

// #region extending/build-a-plugin/reference-15
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Schema\Icon;

final class StatusLink implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'status-link';
    }

    public function schema(): int
    {
        return Panel::SCHEMA;
    }

    public function register(Panel $panel): void
    {
        $panel->navigationItems([
            NavigationItem::make('Status')
                ->url('https://status.shop.example')
                ->icon(Icon::Activity)
                ->openUrlInNewTab(),
        ]);
    }
}
// #endregion extending/build-a-plugin/reference-15
