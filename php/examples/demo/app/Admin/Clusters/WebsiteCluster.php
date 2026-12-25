<?php

declare(strict_types=1);

namespace App\Admin\Clusters;

use App\Admin\Desk;
use Halogen\Attributes\Navigation;
use Halogen\Cluster;
use Halogen\Schema\Icon;

/** What keeps the magazine's website working. */
#[Navigation(icon: Icon::Globe, group: Desk::Administration)]
final class WebsiteCluster extends Cluster {}
