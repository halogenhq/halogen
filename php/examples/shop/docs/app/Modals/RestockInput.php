<?php

declare(strict_types=1);

namespace Docs\Modals;

// #region actions/modals/1
use Halogen\Action\Input;

final readonly class RestockInput implements Input
{
    public function __construct(public int $quantity) {}
}
// #endregion actions/modals/1
