<?php

declare(strict_types=1);

namespace Docs\RecordPages\Orders;

// #region resources/record-pages/relation-url
use App\Models\Customer;
use Docs\Relations\CustomerOrders;

final class OrderLinks
{
    public function of(Customer $customer): string
    {
        return CustomerResource::relationUrl($customer, CustomerOrders::class);
    }
}
// #endregion resources/record-pages/relation-url
