<?php

declare(strict_types=1);

namespace App\Admin\Clusters;

use App\Admin\Desk;
use Halogen\Attributes\Navigation;
use Halogen\Cluster;
use Halogen\Schema\Icon;

/** The work behind the panel: the queues, what failed in them, the schedule, the feature flags, and the calls to and from other services. */
#[Navigation(icon: Icon::ServerCog, group: Desk::Administration)]
final class OperationsCluster extends Cluster {}
