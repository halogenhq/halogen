<?php

declare(strict_types=1);

namespace Halogen\Widgets;

/** @internal */
enum Figure
{
    case Count;
    case Sum;
    case Average;
    case Min;
    case Max;
}
