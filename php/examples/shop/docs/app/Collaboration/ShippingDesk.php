<?php

declare(strict_types=1);

namespace Docs\Collaboration;

// #region panels/collaboration/discussions-4
use Halogen\Action\Input;

final readonly class ShippingDesk implements Input
{
    public function __construct(public int $to_ship) {}
}
// #endregion panels/collaboration/discussions-4
