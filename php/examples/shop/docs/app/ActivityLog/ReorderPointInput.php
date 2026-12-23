<?php

declare(strict_types=1);

namespace Docs\ActivityLog;

use Halogen\Action\Input;

final readonly class ReorderPointInput implements Input
{
    public function __construct(public int $reorder_below) {}
}
