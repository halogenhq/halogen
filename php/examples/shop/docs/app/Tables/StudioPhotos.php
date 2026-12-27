<?php

declare(strict_types=1);

namespace Docs\Tables;

// #region tables/image-column/related
use App\Models\Product;
use Halogen\Files\NamedImage;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Http;

/** The photos that the studio keeps of each product. */
final class StudioPhotos
{
    /**
     * @param  Collection<int, Product>  $products
     * @return array<int, list<NamedImage>>
     */
    public static function of(Collection $products): array
    {
        /** @var array<int, list<array{name: string, url: string|null}>> $photos */
        $photos = Http::post('https://api.studio.example/photos', ['products' => $products->modelKeys()])->throw()->json();

        return array_map(fn (array $of): array => array_map(fn (array $photo): NamedImage => new NamedImage($photo['name'], $photo['url']), $of), $photos);
    }
}
// #endregion tables/image-column/related
