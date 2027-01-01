<?php

declare(strict_types=1);

namespace Docs\Forms;

// #region forms/form-actions/input
use App\Models\Product;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Form\TextInput;
use Illuminate\Support\Str;

/** @extends FormAction<Product, ComposeSkuInput> */
final class ComposeSku extends FormAction
{
    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label('Compose')
            ->button()
            ->modalHeading('Compose the SKU')
            ->modalSubmitActionLabel('Fill in the SKU')
            ->schema(ComposeSkuInput::class, fn (Columns $input): array => [
                TextInput::make($input->department)->required()->maxLength(3)->placeholder('AUD'),
                TextInput::make($input->number)->required()->minValue(1)->maxValue(9999),
            ]);
    }

    /** @param Columns<Product> $product */
    public function handle(FormState $state, Columns $product, ComposeSkuInput $input): null
    {
        $state->set($product->sku, sprintf('%s-%04d', Str::upper($input->department), $input->number));

        return null;
    }
}
// #endregion forms/form-actions/input
