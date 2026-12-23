<?php

declare(strict_types=1);

namespace App\Http\Controllers;

use App\Admin\Blocks\MeetupCard;
use App\Models\Post;
use Halogen\RichContent\RichContentRenderer;
use Illuminate\Contracts\View\View;

/** Shows a post as the website will, to whoever holds the signed link that the panel gave. */
final class PostPreviewController
{
    public function __invoke(Post $post): View
    {
        return view('posts.preview', [
            'post' => $post,
            'content' => RichContentRenderer::make()->customBlocks(MeetupCard::class)->fileAttachmentsDisk('local')->toHtml($post->content),
        ]);
    }
}
