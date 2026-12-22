<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum PhoneFormat: string
{
    case International = 'international';
    case National = 'national';
}
