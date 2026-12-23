<?php

declare(strict_types=1);

namespace Halogen\Events;

/** How an import ended. One that failed or was cancelled keeps the rows that it wrote. */
enum ImportEnd
{
    case Finished;
    case Failed;
    case Cancelled;
}
