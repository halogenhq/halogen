<?php

declare(strict_types=1);

namespace Docs\Results\Data;

use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionChange;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Product, MoveInput> */
final class MoveProduct extends Action
{
    protected string $model = Product::class;

    public function __construct(private readonly Shelves $shelves) {}

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(MoveInput::class, fn (Columns $input): array => [TextInput::make($input->shelf)->required()]);
    }

    // #region actions/results-and-undo/changes
    public function handle(Model $record, Input $input): ActionResult
    {
        $before = $this->shelves->move($record, $input->shelf);
        $this->changed(ActionChange::make('shelf', 'Shelf', $before, $input->shelf));

        return ActionResult::success('Product moved.');
    }
    // #endregion actions/results-and-undo/changes
}
