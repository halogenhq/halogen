<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;

/** An enum whose cases have colors, which its toggle buttons show. */
interface HasColor
{
    public function color(): Color|CustomColor;
}
