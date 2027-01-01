<?php

declare(strict_types=1);

namespace Halogen\Barcodes;

use Halogen\Action\ActionResult;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

/**
 * Opens the labels of the selected records on a page that prints them:
 *
 *     final class PrintProductLabels extends PrintLabels
 *     {
 *         public function ability(): string { return 'view'; }
 *
 *         public function labels(Columns $product): Labels
 *         {
 *             return Labels::make(Barcode::make($product->barcode))->textUsing(fn (Product $product): string => $product->name);
 *         }
 *     }
 *
 * @template TModel of Model
 *
 * @extends BulkCollectionAction<TModel, NoInput>
 */
abstract class PrintLabels extends BulkCollectionAction
{
    /** How many records one run takes. */
    private const int MOST = 1000;

    /** @param Columns<TModel> $record */
    abstract public function labels(Columns $record): Labels;

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Print labels'))->pastLabel(__('Printed labels'))->icon(Icon::Printer);
    }

    /** @param Collection<int, TModel> $records */
    final public function handle(Collection $records): ActionResult
    {
        if ($records->count() > self::MOST) {
            return ActionResult::danger(__('Choose at most :count records.', ['count' => self::MOST]));
        }
        $labels = $this->labels(new Columns($this->model()))->of($records);

        return $labels['labels'] === []
            ? ActionResult::danger(__('None of these records has a code that fits.'))
            : ActionResult::none()->redirect(LabelsPage::url(['labels' => app(KeptLabels::class)->keep($labels)]));
    }
}
