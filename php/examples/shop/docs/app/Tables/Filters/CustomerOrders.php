<?php

declare(strict_types=1);

namespace Docs\Tables\Filters;

use Halogen\Action\Input;

// #region tables/filters/customer-orders
final readonly class CustomerOrders implements Input
{
    public function __construct(public ?int $customer_id, public ?string $min_total) {}
}
// #endregion tables/filters/customer-orders
