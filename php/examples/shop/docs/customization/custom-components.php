<?php

declare(strict_types=1);

use App\Models\Product;
use Docs\Components\StockStepper;
use Halogen\Eloquent\Columns;
use Halogen\Form\CustomLayout;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Schema\Operation;
use Illuminate\Support\Facades\Auth;

$product = new Columns(Product::class);

return [
    'extending/custom-components/default' => Form::make([
        // #region extending/custom-components/default
        StockStepper::make($product->stock, step: 10)->default(20),
        // #endregion extending/custom-components/default
    ]),
    'extending/custom-components/user-props' => Form::make([
        // #region extending/custom-components/user-props
        StockStepper::make($product->stock, step: Auth::user()?->isAdmin() ? 50 : 10)->required(),
        // #endregion extending/custom-components/user-props
    ]),
    'extending/custom-components/13' => Form::make([
        // #region extending/custom-components/13
        CustomLayout::make('ShelfTag')
            ->props(['currency' => 'USD'])
            ->columnSpan(1)
            ->hiddenOn(Operation::View)
            ->schema([
                TextInput::make($product->price)->prefix('$')->required(),
                TextInput::make($product->sale_price)->prefix('$')->nullable(),
            ]),
        // #endregion extending/custom-components/13
    ]),
];
