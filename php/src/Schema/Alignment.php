<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum Alignment: string
{
    case Start = 'start';
    case Center = 'center';
    case End = 'end';
}
