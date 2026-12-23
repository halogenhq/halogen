<?php

declare(strict_types=1);

use App\Enums\ShippingMethod;
use App\Models\Order;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\Hidden;
use Illuminate\Support\Facades\Auth;

$order = new Columns(Order::class);
$product = new Columns(Product::class);

return [
    'forms/field-basics/hidden-3' => Form::make([
        // #region forms/field-basics/hidden-3
        Hidden::make($order->shipping_method)->default(ShippingMethod::Pickup),
        // #endregion forms/field-basics/hidden-3
    ]),
    'forms/field-basics/hidden-2' => Form::make([
        // #region forms/field-basics/hidden-2
        FileUpload::make($product->manual)
            ->acceptedFileTypes('application/pdf')
            ->storeFileNamesIn($product->manual_name),
        Hidden::make($product->manual_name),
        // #endregion forms/field-basics/hidden-2
    ]),
    'forms/hidden/notes' => Form::make([
        // #region forms/hidden/notes
        Hidden::make($order->notes)->defaultUsing(fn (): string => 'Taken by '.Auth::user()?->name),
        // #endregion forms/hidden/notes
    ]),
];
