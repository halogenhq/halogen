<?php

declare(strict_types=1);

namespace Halogen\Events;

/** How the run of a queued action ended. One that failed or was cancelled keeps what it wrote. */
enum QueuedActionEnd
{
    case Finished;
    case Failed;
    case Cancelled;
}
