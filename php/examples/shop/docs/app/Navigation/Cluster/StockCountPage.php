<?php

declare(strict_types=1);

namespace Docs\Navigation\Cluster;

// #region panels/navigation/clusters-3
use App\Models\Product;
use Halogen\CustomPage;

final class StockCountPage extends CustomPage
{
    public function ability(): string
    {
        return 'viewAny';
    }

    public function abilityModel(): string
    {
        return Product::class;
    }

    public function cluster(): string
    {
        return CatalogCluster::class;
    }

    public function component(): string
    {
        return 'StockCount';
    }
}
// #endregion panels/navigation/clusters-3
