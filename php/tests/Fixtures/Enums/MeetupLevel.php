<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Enums;

enum MeetupLevel: int
{
    case FirstTimer = 1;
    case Regular = 2;
}
