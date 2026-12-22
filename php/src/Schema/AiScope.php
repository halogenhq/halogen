<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum AiScope: string
{
    case Read = 'read';
    case Write = 'write';
    case Delete = 'delete';
    case Actions = 'actions';
}
