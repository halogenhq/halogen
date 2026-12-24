<?php

declare(strict_types=1);

namespace App\Admin\Plugins;

// #region extending/build-a-plugin/reorder-points
use App\Models\Product;
use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\DB;

/**
 * Keeps each product's own reorder point in a table of the plugin's, so that the shop's products need no column for it.
 *
 * @extends RelatedValue<Product, int|null>
 */
final class ReorderPoints extends RelatedValue
{
    public function cast(): string
    {
        return 'integer';
    }

    public function load(Collection $records): iterable
    {
        /** @var iterable<int, int> */
        return DB::table('stock_alert_reorder_points')
            ->whereIn('product_id', $records->modelKeys())
            ->pluck('reorder_below', 'product_id');
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $points = DB::table('stock_alert_reorder_points')->where('product_id', $record->id);
        $old = $points->value('reorder_below');
        if ($old === $value) {
            return null;
        }
        $value === null
            ? $points->delete()
            : $points->updateOrInsert(['product_id' => $record->id], ['reorder_below' => $value]);

        return new Change($old, $value);
    }
}
// #endregion extending/build-a-plugin/reorder-points
