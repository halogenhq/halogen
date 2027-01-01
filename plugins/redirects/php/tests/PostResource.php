<?php

declare(strict_types=1);

namespace Halogen\Redirects\Tests;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Post> */
final class PostResource extends Resource
{
    protected string $model = Post::class;

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function recordTitle(Columns $post): Column
    {
        return $post->title;
    }

    public function form(Columns $post): Form
    {
        return Form::make([TextInput::make($post->title)->required(), TextInput::make($post->slug)->required()]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([TextColumn::make($post->title)]);
    }
}
