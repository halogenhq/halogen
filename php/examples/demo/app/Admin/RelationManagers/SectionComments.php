<?php

declare(strict_types=1);

namespace App\Admin\RelationManagers;

use App\Admin\Actions\Approve;
use App\Admin\Actions\MarkAsSpam;
use App\Enums\CommentStatus;
use App\Models\Category;
use App\Models\Comment;
use Halogen\Action\DeleteAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Schema\Icon;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/** @extends RelationManager<Category, Comment> */
final class SectionComments extends RelationManager
{
    public function relationship(Columns $category): Relation
    {
        return $category->comments;
    }

    public function title(): string
    {
        return __('Comments');
    }

    public function icon(): Icon
    {
        return Icon::MessageSquare;
    }

    public function recordTitle(Columns $comment): Column
    {
        return $comment->author_name;
    }

    public function form(Columns $comment): Form
    {
        return Form::make([
            TextInput::make($comment->author_name)->label(__('Author'))->required()->maxLength(255),
            Textarea::make($comment->body)->required(),
        ]);
    }

    public function table(Columns $comment): Table
    {
        return Table::make([
            TextColumn::make($comment->author_name)->label(__('Author'))->searchable(),
            TextColumn::relationship($comment->post->title)->label(__('Post'))->limit(40),
            TextColumn::make($comment->body)->searchable()->wrap()->lineClamp(2),
            TextColumn::make($comment->status)->badge()->labels(CommentStatus::options())->colors(CommentStatus::colors()),
            TextColumn::make($comment->created_at)->label(__('Received'))->since()->sortable(),
        ])
            ->filters([SelectFilter::enum($comment->status)])
            ->defaultSort($comment->created_at, SortDirection::Descending)
            ->recordActions([Approve::class, MarkAsSpam::class, DeleteAction::make()])->toolbarActions([]);
    }
}
