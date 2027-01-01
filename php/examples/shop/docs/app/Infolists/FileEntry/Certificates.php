<?php

declare(strict_types=1);

namespace Docs\Infolists\FileEntry;

// #region infolists/file-entry/loaded
use App\Models\Product;
use Halogen\Files\EntryFile;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Storage;

final class Certificates
{
    /**
     * @param  Collection<int, Product>  $products
     * @return array<int, list<EntryFile>>
     */
    public static function of(Collection $products): array
    {
        $files = [];
        foreach ($products as $product) {
            foreach (array_values(Storage::disk('local')->files("certificates/{$product->id}")) as $place => $path) {
                $files[$product->id][] = new EntryFile($path, 'Certificate '.($place + 1).'.pdf');
            }
        }

        return $files;
    }
}
// #endregion infolists/file-entry/loaded
