<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasLabel;

enum MeetupKind: string implements HasLabel
{
    use Labelled;

    case Talk = 'talk';
    case Workshop = 'workshop';
    case Social = 'social';
}
