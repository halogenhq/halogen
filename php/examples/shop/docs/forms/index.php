<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Product;
use Docs\Forms\Index\CustomerResource;
use Halogen\Eloquent\Columns;

$customer = new Columns(Customer::class);
$product = new Columns(Product::class);

return [
    'forms/index/2' => (new CustomerResource)->form($customer),
];
