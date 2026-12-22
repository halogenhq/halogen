<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum RunState: string
{
    case Queued = 'queued';
    case Finished = 'finished';
    case Cancelled = 'cancelled';
}
