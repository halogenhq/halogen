<?php

declare(strict_types=1);

namespace App\Enums;

enum MeetupKind: string
{
    case Talk = 'talk';
    case Workshop = 'workshop';
    case Social = 'social';
}
