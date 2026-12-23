<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Halogen\Cluster;
use Halogen\Schema\Icon;

final class SiteCluster extends Cluster
{
    public function navigationIcon(): Icon
    {
        return Icon::Globe;
    }

    public function navigationGroup(): string
    {
        return 'Administration';
    }
}
