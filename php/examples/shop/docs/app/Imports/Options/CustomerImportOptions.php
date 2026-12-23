<?php

declare(strict_types=1);

namespace Docs\Imports\Options;

// #region resources/exports/imports-4
use Halogen\Action\Input;

final readonly class CustomerImportOptions implements Input
{
    /** @param int $discount  The percent off every order of the customers that the file adds. */
    public function __construct(public int $discount = 0) {}
}
// #endregion resources/exports/imports-4
