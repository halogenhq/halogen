<?php

declare(strict_types=1);

namespace App\Admin;

use App\Models\Comment;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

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
            Select::relationship($comment->post->title)->required(),
            TextInput::make($comment->author_name)->required()->maxLength(255),
            TextInput::make($comment->author_email)->required(),
            TextInput::make($comment->body)->required()->maxLength(10_000),
        ]);
    }

    public function table(Columns $comment): Table
    {
        return Table::make([
            TextColumn::make($comment->author_name),
            TextColumn::make($comment->body),
            TextColumn::relationship($comment->post->title),
            TextColumn::make($comment->status),
            TextColumn::make($comment->created_at),
        ]);
    }
}
