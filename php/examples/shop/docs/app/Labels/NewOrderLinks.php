<?php

declare(strict_types=1);

namespace Docs\Labels;

// #region resources/labels-and-urls/linking-5
use App\Admin\OrderResource;
use App\Models\Customer;

final class NewOrderLinks
{
    /** The order form, with the customer chosen. */
    public function for(Customer $customer): string
    {
        return OrderResource::createUrl(['fill' => ['customer_id' => $customer->id]]);
    }
}
// #endregion resources/labels-and-urls/linking-5
