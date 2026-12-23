<?php

declare(strict_types=1);

namespace Docs\Integrations\Coupons;

use Halogen\Action\Input;

final readonly class IssuedRedemption implements Input
{
    public function __construct(public int $coupon_id, public string $customer_email) {}
}
