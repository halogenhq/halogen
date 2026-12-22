<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum ColorFormat: string
{
    case Hex = 'hex';
    case Rgb = 'rgb';
    case Hsl = 'hsl';
    case Oklch = 'oklch';
}
