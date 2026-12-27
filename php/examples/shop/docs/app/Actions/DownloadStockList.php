<?php

declare(strict_types=1);

namespace Docs\Actions;

// #region actions/results/download-list
use App\Models\Product;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\ResourceAction;
use Halogen\Schema\Icon;

/** @extends ResourceAction<Product> */
final class DownloadStockList extends ResourceAction
{
    public function ability(): string
    {
        return 'viewAny';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Stock list')->icon(Icon::Download)->downloads();
    }

    public function handle(): ActionResult
    {
        return ActionResult::download(response()->streamDownload(function (): void {
            echo "SKU,Stock\n";
            foreach (Product::query()->orderBy('sku')->cursor() as $product) {
                echo "{$product->sku},{$product->stock}\n";
            }
        }, 'stock-list.csv', ['Content-Type' => 'text/csv']));
    }
}
// #endregion actions/results/download-list
