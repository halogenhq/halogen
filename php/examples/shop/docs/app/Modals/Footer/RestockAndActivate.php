<?php

declare(strict_types=1);

namespace Docs\Modals\Footer;

// #region actions/modals/6
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FooterAction;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Product, RestockInput> */
final class RestockAndActivate extends Action implements FooterAction
{
    protected string $model = Product::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::CircleCheck)
            ->schema(RestockInput::class, fn (Columns $input): array => [
                TextInput::make($input->quantity)->required()->minValue(1),
            ])
            ->modalDescription('The product goes on sale with these units.');
    }

    public function fillFrom(Model $record, Input $parent): Input
    {
        return $parent;
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['status' => ProductStatus::Active, 'stock' => $record->stock + $input->quantity])->save();

        return ActionResult::success("{$record->name} is on sale.");
    }
}
// #endregion actions/modals/6
