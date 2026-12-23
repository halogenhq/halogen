<?php

declare(strict_types=1);

namespace App\Admin;

use App\Models\Post;
use App\Models\User;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Table\IconColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;

/** @extends \Halogen\Resource<Post> */
final class PostResource extends Resource
{
    protected string $model = Post::class;

    private const int MAX_DRAFTS = 20;

    /** Writers reach their own posts alone. */
    public function query(Builder $query): Builder
    {
        $user = Auth::user();

        return match (true) {
            ! $user instanceof User => $query->whereRaw('1 = 0'),
            $user->role->isWriter() => $query->where('user_id', $user->id),
            default => $query,
        };
    }

    public function recordTitle(Columns $post): Column
    {
        return $post->title;
    }

    public function version(Columns $post): Column
    {
        return $post->lock_version;
    }

    public function tenantOwnershipRelationship(Columns $post): Relation
    {
        return $post->publication;
    }

    public function form(Columns $post): Form
    {
        return Form::make([
            TextInput::make($post->title)->required()->maxLength(255),
            Select::relationship($post->category->name),
            Select::relationship($post->reviewer->name)->visibleFor('assignReviewer'),
            TextInput::make($post->reading_time),
            TextInput::make($post->fee)->visibleFor('viewFee'),
            Toggle::make($post->published)->visibleFor('publishPosts'),
            TextInput::make($post->seo_title)->maxLength(255),
        ]);
    }

    public function table(Columns $post): Table
    {
        return Table::make([
            TextColumn::make($post->title),
            TextColumn::make($post->stage),
            TextColumn::relationship($post->user->name),
            IconColumn::boolean($post->published),
            TextColumn::make($post->published_at),
            TextColumn::make($post->fee)->visibleFor('viewFee'),
        ]);
    }

    /** Readers read about 200 words a minute, which estimates the time that no editor set. */
    public function mutateBeforeFill(Model $post, array $attributes): array
    {
        $minutes = max(1, (int) ceil(str_word_count(strip_tags((string) $post->content)) / 200));

        return [...$attributes, 'reading_time' => $attributes['reading_time'] ?? $minutes];
    }

    /** A new post's author is the staff member who creates it. */
    public function mutateBeforeCreate(array $attributes): array
    {
        return [...$this->published($attributes), 'user_id' => Auth::id()];
    }

    public function mutateBeforeSave(Model $post, array $attributes): array
    {
        return $post->published_at === null ? $this->published($attributes) : $attributes;
    }

    public function beforeCreate(Model $post): void
    {
        $user = Auth::user();
        if (! $user instanceof User || ! $user->role->isWriter()) {
            return;
        }
        $drafts = $user->posts()->where('published', false)->count();
        abort_if($drafts >= self::MAX_DRAFTS, 409, __('You have :count drafts. Publish or delete one before starting another.', ['count' => $drafts]));
    }

    public function beforeSave(Model $post): void
    {
        $user = Auth::user();
        abort_if($user instanceof User && $user->role->isWriter() && $post->getOriginal('published') === true, 409, __('An editor changes a post once it\'s published.'));
    }

    public function afterCreate(Model $post): void
    {
        $this->refuseTakenSlug($post);
    }

    public function afterSave(Model $post): void
    {
        $this->refuseTakenSlug($post);
    }

    /** The model derives the slug as it saves, so only the saved post tells whether another has it. */
    private function refuseTakenSlug(Post $post): void
    {
        $isTaken = Post::query()->where('publication_id', $post->publication_id)->where('slug', $post->slug)->whereKeyNot($post->id)->exists();
        abort_if($isTaken, 409, __('Another post already has the address ":slug". Choose another title.', ['slug' => $post->slug]));
    }

    /**
     * A post that an editor publishes without a date goes out now.
     *
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    private function published(array $attributes): array
    {
        return ($attributes['published'] ?? false) === true ? [...$attributes, 'published_at' => $attributes['published_at'] ?? now()] : $attributes;
    }
}
