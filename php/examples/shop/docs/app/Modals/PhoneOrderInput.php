<?php

declare(strict_types=1);

namespace Docs\Modals;

// #region actions/modals/5
use Halogen\Action\Input;
use Illuminate\Support\Carbon;

final readonly class PhoneOrderInput implements Input
{
    public function __construct(
        public string $number,
        public string $total,
        public string $shipping_country,
        public Carbon $placed_at,
    ) {}
}
// #endregion actions/modals/5
