<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Programme;

use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Comment;
use Illuminate\Database\Eloquent\Builder;

/** @extends \Halogen\Resource<Comment> */
final class CommentResource extends Resource
{
    protected string $model = Comment::class;

    public function form(Columns $comment): Form
    {
        return Form::make([TextInput::make($comment->body)->required()]);
    }

    public function infolist(Columns $comment): Infolist
    {
        return Infolist::make([TextEntry::make($comment->body)]);
    }

    public function table(Columns $comment): Table
    {
        return Table::make([TextColumn::make($comment->body)])
            ->searchable([$comment->body])
            ->searchUsing(fn (Builder $query, string $search, mixed $user) => $query->where('body', $search));
    }
}
