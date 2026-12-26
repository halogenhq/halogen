<?php

declare(strict_types=1);

namespace Docs\Navigation\Cluster;

// #region panels/navigation/clusters-1
use Halogen\Attributes\Navigation;
use Halogen\Cluster;
use Halogen\Schema\Icon;

#[Navigation(icon: Icon::Store, sort: 2)]
final class CatalogCluster extends Cluster {}
// #endregion panels/navigation/clusters-1
