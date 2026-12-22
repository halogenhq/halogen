<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum InputMode: string
{
    case Decimal = 'decimal';
    case Numeric = 'numeric';
    case Tel = 'tel';
    case Url = 'url';
}
