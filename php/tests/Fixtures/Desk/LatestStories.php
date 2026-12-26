<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Eloquent\Columns;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;
use Illuminate\Database\Eloquent\Builder;
use SortDirection;

/** @extends TableWidget<Post> */
final class LatestStories extends TableWidget
{
    protected string $resource = StoryResource::class;

    public function content(Context $context, WidgetTable $table, Columns $columns): WidgetTable
    {
        $own = $context->record(Post::class);

        return $table->queryUsing(fn (Builder $query): Builder => $query->whereKeyNot($own->getKey())->orWhere('title', 'Secret'))
            ->defaultSort($columns->published_at, SortDirection::Descending)
            ->withoutSearch()
            ->limit(2)
            ->recordActions();
    }
}
