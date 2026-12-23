<?php

declare(strict_types=1);

namespace Docs\Forms;

// #region forms/expressions/live-fields-4
use Halogen\Action\Input;

final readonly class ShipInput implements Input
{
    public function __construct(
        public string $carrier,
        public string $tracking_number,
    ) {}
}
// #endregion forms/expressions/live-fields-4
