<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum SplitKey: string
{
    case Tab = 'Tab';
    case Space = ' ';
    case Comma = ',';
    case Semicolon = ';';
}
