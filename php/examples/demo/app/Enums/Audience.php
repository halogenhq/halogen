<?php

declare(strict_types=1);

namespace App\Enums;

enum Audience: string
{
    case Beginners = 'beginners';
    case Experts = 'experts';
    case Students = 'students';
    case Teams = 'teams';
}
