<?php

declare(strict_types=1);

namespace Docs\Modals;

// #region actions/modals/1
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Product, RestockInput> */
final class Restock extends Action
{
    protected string $model = Product::class;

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

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->increment('stock', $input->quantity);

        return ActionResult::success("{$record->name} now has {$record->stock} units.");
    }
}
// #endregion actions/modals/1
