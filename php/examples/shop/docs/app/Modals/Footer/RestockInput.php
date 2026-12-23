<?php

declare(strict_types=1);

namespace Docs\Modals\Footer;

// #region actions/modals/6
use Halogen\Action\Input;

final readonly class RestockInput implements Input
{
    public function __construct(public int $quantity) {}
}
// #endregion actions/modals/6
