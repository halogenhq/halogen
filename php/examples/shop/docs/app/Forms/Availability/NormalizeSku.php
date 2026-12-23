<?php

declare(strict_types=1);

namespace Docs\Forms\Availability;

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

    public function ability(): string
    {
        return 'create';
    }

    // #region forms/form-actions/availability
    public function definition(Definition $action): Definition
    {
        return $action
            ->label('Capitalize')
            ->authorizationNotification()
            ->authorizationMessage('Only an admin changes the catalog.');
    }
    // #endregion forms/form-actions/availability

    public function handle(FormState $state, Columns $product): ?ActionResult
    {
        $state->set($product->sku, Str::upper($state->get($product->sku) ?? ''));

        return null;
    }
}
