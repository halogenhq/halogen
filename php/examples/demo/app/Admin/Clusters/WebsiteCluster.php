<?php

declare(strict_types=1);

namespace App\Admin\Clusters;

use App\Admin\Desk;
use Halogen\Cluster;
use Halogen\Schema\Icon;

/** What keeps the magazine's website working. */
final class WebsiteCluster extends Cluster
{
    public function navigationGroup(): string
    {
        return Desk::Administration->value;
    }

    public function navigationIcon(): Icon
    {
        return Icon::Globe;
    }
}
