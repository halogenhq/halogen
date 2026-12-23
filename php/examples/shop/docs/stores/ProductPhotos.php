<?php

declare(strict_types=1);

namespace App\Stores;

// #region resources/record-stores/1
use App\Models\ProductPhoto;
use Halogen\Eloquent\Columns;
use Halogen\Stores\DeletesRecords;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Support\Collection;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Str;
use SortDirection;

/**
 * @extends RecordStore<ProductPhoto>
 *
 * @implements FindsRecords<ProductPhoto>
 */
final class ProductPhotos extends RecordStore implements DeletesRecords, FindsRecords
{
    protected string $model = ProductPhoto::class;

    public function records(SourceQuery $query): SourcePage
    {
        $photos = (new Collection(Storage::disk('public')->files('products')))
            ->map(fn (string $path): ?ProductPhoto => $this->find(basename($path)))
            ->filter()
            ->filter(fn (ProductPhoto $photo): bool => $query->search === null || Str::contains($photo->name, $query->search, ignoreCase: true));

        // The last one is always the key.
        $order = [];
        foreach ($query->sort as $column => $direction) {
            $order[] = [$column, $direction === SortDirection::Descending ? 'desc' : 'asc'];
        }

        return new SourcePage(
            $photos->sortBy($order)->slice($query->offset(), $query->perPage),
            total: $photos->count(),
        );
    }

    public function sortable(Columns $photo): array
    {
        return [$photo->name, $photo->size];
    }

    public function isSearchable(): bool
    {
        return true;
    }

    public function find(string $key): ?ProductPhoto
    {
        $path = "products/{$key}";
        if (Str::startsWith($key, '.') || Str::contains($key, ['/', '\\']) || Storage::disk('public')->missing($path)) {
            return null;
        }

        return (new ProductPhoto)->forceFill(['name' => $key, 'size' => Storage::disk('public')->size($path)]);
    }

    public function delete(string $key): void
    {
        abort_if($this->find($key) === null, 404);

        Storage::disk('public')->delete("products/{$key}");
    }
}
// #endregion resources/record-stores/1
