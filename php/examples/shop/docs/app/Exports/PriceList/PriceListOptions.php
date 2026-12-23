<?php

declare(strict_types=1);

namespace Docs\Exports\PriceList;

// #region resources/exports/9
use Halogen\Action\Input;

final readonly class PriceListOptions implements Input
{
    /** @param int $discount  The percent that the list takes off each price, for a wholesale customer. */
    public function __construct(public int $discount) {}
}
// #endregion resources/exports/9
