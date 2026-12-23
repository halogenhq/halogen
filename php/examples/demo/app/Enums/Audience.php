<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasLabel;

enum Audience: string implements HasLabel
{
    use Labelled;

    case Beginners = 'beginners';
    case Experts = 'experts';
    case Students = 'students';
    case Teams = 'teams';
}
