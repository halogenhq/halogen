<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Programme;

use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends RelationManager<Post, Comment> */
final class PostComments extends RelationManager
{
    public function relationship(Columns $post): Relation
    {
        return $post->comments;
    }

    public function form(Columns $comment): Form
    {
        return Form::make([TextInput::make($comment->body)->required()]);
    }

    public function table(Columns $comment): Table
    {
        return Table::make([TextColumn::make($comment->body)]);
    }
}
