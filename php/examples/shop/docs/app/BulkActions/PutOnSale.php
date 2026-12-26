<?php

declare(strict_types=1);

namespace Docs\BulkActions;

// #region actions/bulk-actions/3
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Fail;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;

/** @extends BulkAction<Product, Discount> */
final class PutOnSale extends BulkAction
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Percent)
            ->schema(Discount::class, fn (Columns $input): array => [
                TextInput::make($input->percent)->label('Discount')->required()->minValue(5)->maxValue(70)->suffix('%'),
            ])
            ->atomic()
            ->failureNotificationTitle("The sale didn't start");
    }

    public function handle(Product $product, Discount $input): void
    {
        if ($product->status !== ProductStatus::Active) {
            throw new Fail("{$product->name} isn't in the store");
        }

        $product->forceFill(['sale_price' => round((float) $product->price * (100 - $input->percent) / 100, 2)])->save();
    }
}
// #endregion actions/bulk-actions/3
