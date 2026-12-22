<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum SubNavigationPosition: string
{
    case Start = 'start';
    case End = 'end';
    case Top = 'top';
}
