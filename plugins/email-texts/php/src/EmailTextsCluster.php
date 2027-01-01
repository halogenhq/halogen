<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Halogen\Attributes\Navigation;
use Halogen\Cluster;
use Halogen\Schema\Icon;

/** Gathers the pages of the emails, unless the application names a place for them. */
#[Navigation(icon: Icon::Mail)]
final class EmailTextsCluster extends Cluster
{
    public function title(): string
    {
        return __('Email texts');
    }
}
