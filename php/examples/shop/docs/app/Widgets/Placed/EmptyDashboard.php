<?php

declare(strict_types=1);

namespace Docs\Widgets\Placed;

use Docs\Widgets\HomeDashboard;

/** A home of the panel's own widgets. */
final class EmptyDashboard extends HomeDashboard
{
    public function widgets(): array
    {
        return [];
    }
}
