<?php

declare(strict_types=1);

namespace App\Admin;

use App\Enums\CommentStatus;
use App\Models\Comment;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/** @extends \Halogen\Resource<Comment> */
final class CommentResource extends Resource
{
    protected string $model = Comment::class;

    public function recordTitle(Columns $comment): Column
    {
        return $comment->author_name;
    }

    public function version(Columns $comment): Column
    {
        return $comment->lock_version;
    }

    public function tenantOwnershipRelationship(Columns $comment): Relation
    {
        return $comment->post;
    }

    public function form(Columns $comment): Form
    {
        return Form::make([
            Select::relationship($comment->post->title)->label(__('Post'))->searchable()->tableSelect()->required(),
            TextInput::make($comment->author_name)->required()->maxLength(255),
            TextInput::make($comment->author_email)->email()->required(),
            Textarea::make($comment->body)->required()->maxLength(10_000)->rows(6)->autosize()->columnSpanFull(),
            Select::enum($comment->status)->required(),
            TextInput::make($comment->ip_address)->label(__('IP address'))->ip()->nullable()->readOnly(),
        ]);
    }

    public function table(Columns $comment): Table
    {
        return Table::make([
            TextColumn::make($comment->author_name)->label(__('Author'))->searchable(),
            TextColumn::make($comment->body)->searchable()->wrap()->lineClamp(2),
            TextColumn::relationship($comment->post->title)->label(__('Post'))->limit(40),
            TextColumn::make($comment->status)->badge()->labels(CommentStatus::options())->colors([
                CommentStatus::Pending->value => Color::Warning,
                CommentStatus::Approved->value => Color::Success,
                CommentStatus::Spam->value => Color::Danger,
            ]),
            TextColumn::make($comment->created_at)->label(__('Received'))->since()->sortable(),
        ])->filters([
            SelectFilter::relationship($comment->post->title)->label(__('Post'))->searchable(),
        ])->defaultSort($comment->created_at, SortDirection::Descending);
    }
}
