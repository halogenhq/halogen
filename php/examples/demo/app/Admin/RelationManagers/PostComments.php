<?php

declare(strict_types=1);

namespace App\Admin\RelationManagers;

use App\Admin\Actions\Approve;
use App\Admin\Actions\MarkAsSpam;
use App\Enums\CommentStatus;
use App\Models\Comment;
use App\Models\Post;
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

/** @extends RelationManager<Post, Comment> */
final class PostComments extends RelationManager
{
    public function relationship(Columns $post): Relation
    {
        return $post->comments;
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
            TextColumn::make($comment->body)->searchable()->wrap()->lineClamp(2),
            TextColumn::make($comment->status)->badge()->labels(CommentStatus::options())->colors(CommentStatus::colors()),
            TextColumn::make($comment->created_at)->label(__('Received'))->since()->sortable(),
        ])
            ->filters([SelectFilter::enum($comment->status)])
            ->recordActions([Approve::class, MarkAsSpam::class, DeleteAction::make()])->toolbarActions([]);
    }

    /** A comment needs its reader's email, which the comments' own form asks for. */
    public function headerActions(Columns $comment): array
    {
        return [];
    }
}
