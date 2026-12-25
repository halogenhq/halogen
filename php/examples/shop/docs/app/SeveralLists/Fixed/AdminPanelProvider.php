<?php

declare(strict_types=1);

namespace Docs\SeveralLists\Fixed;

use App\Admin\ProductResource;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Table\SelectFilter;
use Illuminate\Database\Eloquent\Builder;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $resource instanceof ProductResource
                ? $additions->addFilters([self::featuredTags()])
                : null);
    }

    // #region resources/listing-records/fixed-tags
    private static function featuredTags(): SelectFilter
    {
        return SelectFilter::query('tagged')
            ->options(['1' => 'Wireless', '4' => 'Gift idea'])
            ->queryUsing(fn (Builder $products, array $tags) => $products->whereHas('tags', fn (Builder $query) => $query->whereKey($tags)));
    }
    // #endregion resources/listing-records/fixed-tags
}
