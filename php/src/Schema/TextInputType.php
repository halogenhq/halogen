<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum TextInputType: string
{
    case Email = 'email';
    case Number = 'number';
    case Password = 'password';
}
