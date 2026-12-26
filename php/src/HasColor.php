<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;

/** An enum whose cases have colors, which `enum()` reads on a column, an entry, a board and toggle buttons. */
interface HasColor
{
    public function color(): Color|CustomColor;
}
