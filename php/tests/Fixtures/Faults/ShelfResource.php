<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends \Halogen\Resource<Post> */
class ShelfResource extends Resource
{
    protected string $model = Post::class;

    public function form(Columns $post): Form
    {
        return Form::make([]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([TextColumn::make($post->title)]);
    }
}
