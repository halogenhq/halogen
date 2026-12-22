<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum ScreenPartWidth: string
{
    case Full = 'full';
    case Half = 'half';
    case Third = 'third';
}
