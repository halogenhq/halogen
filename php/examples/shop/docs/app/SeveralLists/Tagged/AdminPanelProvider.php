<?php

declare(strict_types=1);

namespace Docs\SeveralLists\Tagged;

// #region resources/pages/tagged-filter
use App\Admin\ProductResource;
use App\Models\Tag;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Table\SelectFilter;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->resourcesUsing(function (Resource $resource, ResourceAdditions $additions): void {
                if ($resource instanceof ProductResource) {
                    $additions->addFilters([
                        SelectFilter::query('tagged')
                            ->label('Tagged')
                            ->placeholder('Choose tags')
                            ->alwaysVisible()
                            ->multiple()
                            ->searchResultsUsing(self::tagsMatching(...))
                            ->optionLabelsUsing(self::tagLabels(...))
                            ->queryUsing(fn (Builder $products, array $tags) => $products->whereHas('tags', fn (Builder $query) => $query->whereKey($tags))),
                    ]);
                }
            });
    }

    /**
     * The first 50 tags whose name holds the search, by name.
     *
     * @return array<string>
     */
    private static function tagsMatching(string $search): array
    {
        return self::labels(Tag::query()->whereLike('name', "%{$search}%")->orderBy('name')->limit(50)->get());
    }

    /**
     * The chosen tags that still exist.
     *
     * @param  list<string>  $ids
     * @return array<string>
     */
    private static function tagLabels(array $ids): array
    {
        return self::labels(Tag::query()->findMany($ids));
    }

    /**
     * @param  Collection<int, Tag>  $tags
     * @return array<string>
     */
    private static function labels(Collection $tags): array
    {
        return $tags->mapWithKeys(fn (Tag $tag): array => [$tag->id => $tag->name])->all();
    }
}
// #endregion resources/pages/tagged-filter
