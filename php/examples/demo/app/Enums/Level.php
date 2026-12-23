<?php

declare(strict_types=1);

namespace App\Enums;

enum Level: string
{
    case Open = 'open';
    case Beginner = 'beginner';
    case Intermediate = 'intermediate';
    case Advanced = 'advanced';
    case Masterclass = 'masterclass';
}
