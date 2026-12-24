<?php

declare(strict_types=1);

namespace App\Http\Controllers;

use App\Enums\CommentStatus;
use App\Events\CommentPosted;
use App\Models\Comment;
use App\Models\Post;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Str;

/** Keeps a reader's comment on a public post for a moderator, and tells the title's queue of it. */
final class CommentController
{
    public function store(Request $request, Post $post): JsonResponse
    {
        abort_unless($post->isPublic() && $post->comments_enabled, 404);
        /** @var array{author_name: string, author_email: string, body: string} $input */
        $input = $request->validate([
            'author_name' => 'required|string|max:255',
            'author_email' => 'required|string|email|max:255',
            'body' => 'required|string|max:10000',
        ]);
        $comment = new Comment;
        $comment->forceFill([
            'author_name' => $input['author_name'],
            'author_email' => Str::lower($input['author_email']),
            'body' => $input['body'],
            'post_id' => $post->id,
            'status' => CommentStatus::Pending,
            'ip_address' => $request->ip(),
        ])->save();
        if ($post->publication !== null) {
            event(new CommentPosted($post->publication->slug, $comment->id));
        }

        return response()->json(['status' => $comment->status], 201);
    }
}
