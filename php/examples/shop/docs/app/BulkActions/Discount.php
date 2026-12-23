<?php

declare(strict_types=1);

namespace Docs\BulkActions;

// #region actions/bulk-actions/3
use Halogen\Action\Input;

final readonly class Discount implements Input
{
    public function __construct(public int $percent) {}
}
// #endregion actions/bulk-actions/3
