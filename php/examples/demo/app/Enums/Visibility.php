<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasLabel;

enum Visibility: string implements HasLabel
{
    use Labelled;

    case Public = 'public';
    case Members = 'members';
    case Private = 'private';
}
