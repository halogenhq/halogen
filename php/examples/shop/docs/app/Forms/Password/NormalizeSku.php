<?php

declare(strict_types=1);

namespace Docs\Forms\Password;

use App\Models\Product;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Illuminate\Support\Str;

/** @extends FormAction<Product> */
final class NormalizeSku extends FormAction
{
    protected string $model = Product::class;

    // #region forms/form-actions/password
    public function definition(Definition $action): Definition
    {
        return $action
            ->label('Capitalize')
            ->requiresPasswordConfirmation();
    }
    // #endregion forms/form-actions/password

    public function handle(FormState $state, Columns $product): ?ActionResult
    {
        $state->set($product->sku, Str::upper($state->get($product->sku) ?? ''));

        return null;
    }
}
