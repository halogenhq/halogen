<?php

declare(strict_types=1);

namespace Docs\Modals;

// #region actions/modals/1
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;

/** @extends Action<Product, RestockInput> */
final class Restock extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::PackagePlus)
            ->schema(RestockInput::class, fn (Columns $input): array => [
                TextInput::make($input->quantity)
                    ->label('Units received')
                    ->required()
                    ->minValue(1)
                    ->maxValue(10_000)
                    ->suffix('units'),
            ])
            ->modalDescription('The units go on sale as soon as you add them.')
            ->modalSubmitActionLabel('Add to stock')
            ->modalWidth(Width::Md);
    }

    public function handle(Product $product, RestockInput $input): ActionResult
    {
        $product->increment('stock', $input->quantity);

        return ActionResult::success("{$product->name} now has {$product->stock} units.");
    }
}
// #endregion actions/modals/1
