<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;

/** An enum whose cases have icons, which its select and its toggle buttons show. */
interface HasIcon
{
    public function icon(): Icon|CustomIcon;
}
