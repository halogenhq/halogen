<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Database\Eloquent\Model;

/** Keeps the old link of a post whose slug changes, in the save's own transaction. */
final class RenamedPosts
{
    public function created(Model&HasLink $post): void
    {
        self::claim($post, self::linkOf($post, $post->getAttribute(self::slug())));
    }

    public function updated(Model&HasLink $post): void
    {
        if (! $post->wasChanged(self::slug())) {
            return;
        }
        [$from, $to] = [self::linkOf($post, $post->getPrevious()[self::slug()] ?? null), self::linkOf($post, $post->getAttribute(self::slug()))];
        self::claim($post, $to);
        // A reader takes one redirect, and never two.
        Redirect::query()->where('to_path', $from)->update(['to_path' => $to]);
        // An editor's redirect of the old link stays as they set it.
        Redirect::query()->firstOrCreate(['from_path' => $from], ['post_id' => $post->getKey(), 'to_path' => $to]);
    }

    /** The post's own old link stops leading elsewhere. The readers of another's never land on this post. */
    private static function claim(Model $post, string $path): void
    {
        $redirect = Redirect::query()->where('from_path', $path)->first();
        if ($redirect === null) {
            return;
        }
        abort_if($redirect->post_id !== $post->getKey(), 409, __('The address ":path" is an old link that leads to :to. Choose another title.', ['path' => $path, 'to' => $redirect->to_path]));
        $redirect->delete();
    }

    private static function linkOf(HasLink $post, mixed $slug): string
    {
        return config()->string('redirects.post_path').$post->linkEnding(is_string($slug) ? $slug : '');
    }

    private static function slug(): string
    {
        return config()->string('redirects.slug');
    }
}
