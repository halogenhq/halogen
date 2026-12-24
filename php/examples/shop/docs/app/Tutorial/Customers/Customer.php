<?php

declare(strict_types=1);

namespace Docs\Tutorial\Customers;

// #region getting-started/tutorial-orders/customers-2
use Database\Factories\CustomerFactory;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;

class Customer extends Model
{
    /** @use HasFactory<CustomerFactory> */
    use HasFactory;
}
// #endregion getting-started/tutorial-orders/customers-2
