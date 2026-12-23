<?php

declare(strict_types=1);

namespace Docs\Modals;

// #region actions/modals/2
use Halogen\Action\Input;

final readonly class ChangeCustomerInput implements Input
{
    public function __construct(public int $customer_id) {}
}
// #endregion actions/modals/2
