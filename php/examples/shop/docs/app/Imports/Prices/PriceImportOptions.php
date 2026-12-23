<?php

declare(strict_types=1);

namespace Docs\Imports\Prices;

// #region resources/importing/cast-options
use Halogen\Action\Input;

final readonly class PriceImportOptions implements Input
{
    /** @param bool $decimal_comma  Whether the file writes 1.299,50 for 1,299.50. */
    public function __construct(public bool $decimal_comma) {}
}
// #endregion resources/importing/cast-options
