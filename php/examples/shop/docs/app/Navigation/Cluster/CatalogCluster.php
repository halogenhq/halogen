<?php

declare(strict_types=1);

namespace Docs\Navigation\Cluster;

// #region panels/navigation/clusters-1
use Halogen\Cluster;
use Halogen\Schema\Icon;

final class CatalogCluster extends Cluster
{
    public function navigationIcon(): Icon
    {
        return Icon::Store;
    }

    public function navigationSort(): int
    {
        return 2;
    }
}
// #endregion panels/navigation/clusters-1
