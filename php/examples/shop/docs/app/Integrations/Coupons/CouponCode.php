<?php

declare(strict_types=1);

namespace Docs\Integrations\Coupons;

// #region integrations/http-api/10
final readonly class CouponCode
{
    public function __construct(public string $code, public int $percentOff) {}
}
// #endregion integrations/http-api/10
