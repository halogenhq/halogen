<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum FontWeight: string
{
    case Thin = 'thin';
    case Extralight = 'extralight';
    case Light = 'light';
    case Normal = 'normal';
    case Medium = 'medium';
    case Semibold = 'semibold';
    case Bold = 'bold';
    case Extrabold = 'extrabold';
    case Black = 'black';
}
