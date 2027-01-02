<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\DateFilter;
use Halogen\Table\IconColumn;
use Halogen\Table\ImageColumn;
use Halogen\Table\QueryFilter;
use Halogen\Table\SelectFilter;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends \Halogen\Resource<Post> */
final class ArchiveResource extends Resource
{
    protected string $model = Post::class;

    public function form(Columns $post): Form
    {
        return Form::make([]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([
            TextColumn::make($post->settings),
            TextColumn::make($post->title)->list()->sortableBy($post->id)->openUrlInNewTab()->description($post->summary), // @phpstan-ignore property.notFound
            TextColumn::sum($post->author->name)->sortable(),
            TextColumn::avg($post->author->password)->searchable(),
            TextColumn::computed('byline', fn (Post $post): string => $post->headline)->sortable()->searchable(), // @phpstan-ignore property.notFound
            TextColumn::computed('byline', fn (Post $post): string => $post->title)->sortableBy($post->comments->id)->searchableBy($post->author->password),
            TextColumn::count($post->comments)->sortable(),
            IconColumn::exists($post->comments)->sortable(),
            ImageColumn::make($post->fee),
            ImageColumn::make($post->id)->alt('Cover')->decorative()->limit(0)->urlUsing(fn (Post $post): string => "/blog/{$post->id}"), // @phpstan-ignore argument.type
            ImageColumn::loaded('photos', fn (): array => [])->disk('public')->openable()->urlUsing(fn (Post $post): string => "/blog/{$post->id}"),
            TextColumn::make($post->published_at)->sortable(),
        ])->filters([
            DateFilter::make($post->title), // @phpstan-ignore argument.type
            DateFilter::make($post->published_at)->name(''),
            DateFilter::query('joined'),
            DateFilter::make($post->published_at)->name('read')->queryUsing(fn () => null),
            QueryFilter::make('mine'),
            TernaryFilter::query('long'),
            TernaryFilter::make($post->featured)->queryUsing(fn () => null),
            SelectFilter::query('section')->emptyOption()->searchResultsUsing(fn (string $search): array => []),
            SelectFilter::make($post->status)->optionLabelsUsing(fn (array $values): array => $values)->queryUsing(fn () => null),
        ])
            ->searchable([$post->author->nickname, $post->author->password]) // @phpstan-ignore property.notFound
            ->tabs([Tab::make('live')->filter($post->stage, 'live'), Tab::make('live')]) // @phpstan-ignore property.notFound
            ->defaultTab('drafts')
            ->paginated([0, 5000])
            ->defaultPaginationPageOption(25)
            ->poll(0)
            ->cursorPaginate();
    }

    public function autosave(): int
    {
        return 0;
    }
}
