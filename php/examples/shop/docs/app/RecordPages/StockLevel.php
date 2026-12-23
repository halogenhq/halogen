<?php

declare(strict_types=1);

namespace Docs\RecordPages;

// #region resources/record-pages/1
use Halogen\Action\Input;

final readonly class StockLevel implements Input
{
    public function __construct(public int $stock) {}
}
// #endregion resources/record-pages/1
