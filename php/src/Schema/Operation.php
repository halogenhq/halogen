<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum Operation: string
{
    case Create = 'create';
    case Edit = 'edit';
    case View = 'view';
}
