<?php

declare(strict_types=1);

namespace App\Admin\Plugins;

// #region extending/build-a-plugin/3
use App\Models\Product;
use Illuminate\Support\Facades\Gate;
use RuntimeException;
use Symfony\Component\HttpFoundation\StreamedResponse;

final class DownloadLowStock
{
    public function __invoke(): StreamedResponse
    {
        Gate::authorize('create', Product::class);
        $products = StockAlerts::lowOnStock()->orderBy('stock')->get();

        return response()->streamDownload(function () use ($products): void {
            $csv = fopen('php://output', 'w') ?: throw new RuntimeException('The download could not start.');
            fputcsv($csv, ['sku', 'name', 'stock'], escape: '');
            foreach ($products as $product) {
                fputcsv($csv, [$product->sku, $product->name, $product->stock], escape: '');
            }
        }, 'low-stock.csv', ['Content-Type' => 'text/csv; charset=utf-8']);
    }
}
// #endregion extending/build-a-plugin/3
