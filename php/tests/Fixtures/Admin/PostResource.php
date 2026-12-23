<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Admin;

use Halogen\Eloquent\Column;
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
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Facades\Auth;

/** @extends \Halogen\Resource<Post> */
final class PostResource extends Resource
{
    protected string $model = Post::class;

    public function form(Columns $post): Form
    {
        return Form::make([
            TextInput::make($post->title)->required()->maxLength(120),
            Select::relationship($post->author->name)->required(),
            Toggle::make($post->featured)->visibleFor('feature'),
            TextInput::make($post->fee)->visibleFor('viewFee'),
        ]);
    }

    public function recordTitle(Columns $post): Column
    {
        return $post->title;
    }

    /** Freelancers reach their own posts and the featured ones. */
    public function query(Builder $query): Builder
    {
        $user = Auth::user();

        return $user instanceof User && $user->role === 'freelancer'
            ? $query->where('author_id', $user->id)->orWhere('featured', true)
            : $query;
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
