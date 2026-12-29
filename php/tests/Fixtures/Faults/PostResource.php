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
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends \Halogen\Resource<Post> */
final class PostResource extends Resource
{
    protected string $model = Post::class;

    public function form(Columns $post): Form
    {
        return Form::make([
            TextInput::make($post->titel), // @phpstan-ignore property.notFound
            TextInput::make($post->settings),
            Toggle::make($post->title), // @phpstan-ignore argument.type
            Select::relationship($post->comments->body), // @phpstan-ignore argument.type
            Select::relationship($post->author->nmae), // @phpstan-ignore property.notFound
            TextInput::make($post->exists), // @phpstan-ignore property.notFound
            ...self::shared($post),
        ]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([
            TextColumn::make($post->comments_count), // @phpstan-ignore property.notFound
            TextColumn::relationship($post->writer->name), // @phpstan-ignore property.notFound
            TextColumn::make($post->fee)->visibleFor('viewFees'),
            IconColumn::boolean($post->published_at), // @phpstan-ignore argument.type
            TextColumn::relationship($post->comments->body)->sortable(),
        ])->filters([
            TernaryFilter::make($post->title), // @phpstan-ignore argument.type
            SelectFilter::enum($post->title), // @phpstan-ignore argument.type
            SelectFilter::make($post->title)->name('heading'),
            SelectFilter::relationship($post->comments->body), // @phpstan-ignore argument.type
            SelectFilter::relationship($post->author->password)->multiple()->emptyOption(),
            SelectFilter::make($post->status)->options(['draft' => 'Draft'])->default('live')->name('heading'),
        ])->defaultSort($post->rank); // @phpstan-ignore property.notFound
    }

    /**
     * @param  Columns<Post>  $post
     * @return list<Field>
     */
    private static function shared(Columns $post): array
    {
        return array_map(fn (string $name) => TextInput::make($post->{$name}), ['title', 'sub_title']); // @phpstan-ignore property.notFound
    }

    public function version(Columns $post): Column
    {
        return $post->title; // @phpstan-ignore return.type
    }
}
