<?php

declare(strict_types=1);

namespace Docs\RecordPages\Orders;

// #region resources/record-pages/relation-url
use App\Admin\RelationManagers\CustomerOrders;
use App\Models\Customer;

final class OrderLinks
{
    public function of(Customer $customer): string
    {
        return CustomerResource::relationUrl($customer, CustomerOrders::class);
    }
}
// #endregion resources/record-pages/relation-url
