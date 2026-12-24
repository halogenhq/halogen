<?php

declare(strict_types=1);

namespace Docs\ActivityLog;

// #region resources/activity-log/reorder-point
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionChange;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\DB;

/** @extends Action<Product, ReorderPointInput> */
final class SetReorderPoint extends Action
{
    protected string $model = Product::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(ReorderPointInput::class, fn (Columns $input): array => [
            TextInput::make($input->reorder_below)->required(),
        ]);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $points = DB::table('stock_alert_reorder_points');
        $old = $points->clone()->where('product_id', $record->id)->value('reorder_below');
        $points->updateOrInsert(['product_id' => $record->id], ['reorder_below' => $input->reorder_below]);
        $this->changed(ActionChange::make('reorder_below', 'Reorder point', $old, $input->reorder_below));

        return ActionResult::success('Reorder point set.');
    }
}
// #endregion resources/activity-log/reorder-point
