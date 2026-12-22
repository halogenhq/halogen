<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum Status: string
{
    case Success = 'success';
    case Warning = 'warning';
    case Danger = 'danger';
    case Info = 'info';
}
