<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum Color: string
{
    case Primary = 'primary';
    case Gray = 'gray';
    case Success = 'success';
    case Warning = 'warning';
    case Danger = 'danger';
    case Info = 'info';
}
