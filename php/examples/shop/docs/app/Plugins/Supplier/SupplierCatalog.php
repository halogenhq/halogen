<?php

declare(strict_types=1);

namespace Docs\Plugins\Supplier;

// #region extending/build-a-plugin/reference-7
use Halogen\Navigation\NavigationGroup;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Schema\Icon;
use Halogen\Security\Directive;

final class SupplierCatalog implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'supplier-catalog';
    }

    public function schema(): int
    {
        return Panel::SCHEMA;
    }

    public function register(Panel $panel): void
    {
        $panel
            ->navigationGroups([NavigationGroup::make('Catalog')->icon(Icon::Package)])
            ->navigationItems([
                NavigationItem::make('Supplier catalog')
                    ->url('https://supplier.example/catalog')
                    ->icon(Icon::Truck)
                    ->group('Catalog')
                    ->openUrlInNewTab(),
            ])
            ->contentSecurityPolicy(Directive::ImgSrc, ['https://images.supplier.example']);
    }
}
// #endregion extending/build-a-plugin/reference-7
