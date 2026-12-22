<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum DateStyle: string
{
    case Short = 'short';
    case Medium = 'medium';
    case Long = 'long';
    case Full = 'full';
}
