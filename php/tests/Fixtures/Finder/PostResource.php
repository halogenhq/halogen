<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Finder;

use Halogen\Action\UrlAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Widgets\ListUrl;
use Illuminate\Database\Eloquent\Builder;

/** @extends \Halogen\Resource<Post> */
final class PostResource extends Resource
{
    public static bool $hasPages = true;

    public static bool $ranksResults = false;

    protected string $model = Post::class;

    public function hasEditPage(): bool
    {
        return self::$hasPages;
    }

    public function hasViewPage(): bool
    {
        return self::$hasPages;
    }

    public function query(Builder $query): Builder
    {
        return $query->where('title', '!=', 'Embargoed');
    }

    public function recordTitle(Columns $post): Column
    {
        return $post->title;
    }

    public function globalSearch(Columns $post): GlobalSearch
    {
        $search = GlobalSearch::make([$post->title, $post->author->name, $post->fee])
            ->limit(3)
            ->sort(1)
            ->queryUsing(fn (Builder $query): Builder => $query->with('author'))
            ->detailsUsing(fn (Post $post): array => ['Author' => $post->author->name ?? ''])
            ->urlUsing(fn (Post $post): ListUrl|string|null => match ($post->title) {
                'Moved' => '/blog/moved',
                'Gathered' => ListUrl::to(self::class)->filter('title', 'Gathered'),
                'Trapped' => "java\tscript:alert(1)",
                default => null,
            })
            ->actions([
                UrlAction::make('Write another')->url('/finder/posts/create')->openUrlInNewTab(),
                UrlAction::make('Feature')->url('/finder/feature')->visibleFor('feature'),
                UrlAction::make('Broken')->url('javascript:alert(1)'),
            ]);

        return self::$ranksResults ? $search->rankResults() : $search;
    }

    public function form(Columns $post): Form
    {
        return Form::make([TextInput::make($post->title), TextInput::make($post->fee)->numeric()->nullable()->visibleFor('viewFee')]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([TextColumn::make($post->title)]);
    }
}
