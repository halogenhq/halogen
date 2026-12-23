<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Field;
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
            TextInput::make($post->titel),
            TextInput::make($post->settings),
            Toggle::make($post->title),
            Select::relationship($post->comments->body),
            Select::relationship($post->author->nmae),
            TextInput::make($post->exists),
            ...self::shared($post),
        ]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([
            TextColumn::make($post->comments_count),
            TextColumn::relationship($post->writer->name),
            TextColumn::make($post->fee)->visibleFor('viewFees'),
            IconColumn::boolean($post->published_at),
        ]);
    }

    /**
     * @param  Columns<Post>  $post
     * @return list<Field>
     */
    private static function shared(Columns $post): array
    {
        return array_map(fn (string $name) => TextInput::make($post->{$name}), ['title', 'sub_title']);
    }

    public function version(Columns $post): Column
    {
        return $post->title;
    }
}
