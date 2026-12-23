<?php

declare(strict_types=1);

namespace App\Admin;

use App\Models\Post;
use Illuminate\Database\Eloquent\Model;

/** The model derives the slug as it saves, so only the saved post tells whether another has it. */
trait RefusesTakenSlug
{
    public function afterCreate(Model $post): void
    {
        $this->refuseTakenSlug($post);
    }

    public function afterSave(Model $post): void
    {
        $this->refuseTakenSlug($post);
    }

    private function refuseTakenSlug(Post $post): void
    {
        $isTaken = Post::query()->where('publication_id', $post->publication_id)->where('slug', $post->slug)->whereKeyNot($post->id)->exists();
        abort_if($isTaken, 409, __('Another post already has the address ":slug". Choose another title.', ['slug' => $post->slug]));
    }
}
