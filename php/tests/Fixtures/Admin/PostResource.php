<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Admin;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Table\IconColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends \Halogen\Resource<Post> */
final class PostResource extends Resource
{
    protected string $model = Post::class;

    public function form(Columns $post): Form
    {
        return Form::make([
            TextInput::make($post->title),
            Select::relationship($post->author->name),
            Toggle::make($post->featured),
        ]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([
            TextColumn::make($post->title),
            TextColumn::relationship($post->author->name),
            TextColumn::make($post->published_at),
            TextColumn::make($post->fee)->visibleFor('viewFee'),
            IconColumn::boolean($post->featured),
        ]);
    }
}
