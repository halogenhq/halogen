<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;

/** An enum whose cases have icons, which `enum()` reads on a column, an entry, a board, a select and toggle buttons. */
interface HasIcon
{
    public function icon(): Icon|CustomIcon;
}
