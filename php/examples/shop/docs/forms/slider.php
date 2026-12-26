<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Product;
use Docs\Forms\Slider\CustomerResource;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Slider;

$customer = new Columns(Customer::class);
$product = new Columns(Product::class);

return [
    'forms/slider/1' => (new CustomerResource)->form($customer),
    'forms/slider/3' => Form::make([
        // #region forms/slider/3
        Slider::make($customer->discount)->minValue(0)->maxValue(30),
        // #endregion forms/slider/3
    ]),
    'forms/slider/step' => Form::make([
        // #region forms/slider/step
        Slider::make($customer->discount)->maxValue(30)->step(5),
        // #endregion forms/slider/step
    ]),
    'forms/slider/4' => Form::make([
        // #region forms/slider/4
        // The warehouse reorders below the low end, up to the high end.
        Slider::range($product->stock_levels)->nullable()->maxValue(200)->step(10),
        // #endregion forms/slider/4
    ]),
];
