<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Post;
use SortDirection;

/** @extends \Halogen\Resource<Post> */
final class FeedResource extends Resource
{
    protected string $model = Post::class;

    public function slug(): string
    {
        return 'feed';
    }

    public function form(Columns $post): Form
    {
        return Form::make([]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([
            TextColumn::make($post->title)->searchable(),
            TextColumn::make($post->status)->sortable(),
            TextColumn::relationship($post->author->name)->sortable(),
            TextColumn::count($post->comments),
            TextColumn::make($post->created_at)->sortable(),
        ])->paginated([2, 5])->cursorPaginate()->withoutSplitSearchTerms()->defaultSort($post->status, SortDirection::Descending);
    }
}
