<?php

declare(strict_types=1);

namespace Docs\Integrations\Coupons;

// #region integrations/http-api/10
use Halogen\Action\Input;

final readonly class IssuedCoupon implements Input
{
    public function __construct(public string $code, public int $percent_off) {}
}
// #endregion integrations/http-api/10
