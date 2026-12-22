<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum RecordAbility: string
{
    case View = 'view';
    case Update = 'update';
    case Delete = 'delete';
}
