<?php

declare(strict_types=1);

namespace Docs\Queued;

use Docs\Widgets\HomeDashboard;

final class SystemDashboard extends HomeDashboard
{
    public function headerActions(): array
    {
        return [BackUp::class];
    }

    public function widgets(): array
    {
        return [];
    }
}
