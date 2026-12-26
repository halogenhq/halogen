<?php

declare(strict_types=1);

namespace App\Http\Controllers;

use App\Admin\Blocks\MeetupCard;
use App\Models\Post;
use App\Models\Publication;
use App\Settings\PublicationSettings;
use Halogen\RichContent\RichContentRenderer;
use Illuminate\Contracts\View\View;
use Illuminate\Support\HtmlString;

/** Shows a public post of a title on the website, where the newsletter's stories link to. Any other post isn't found. */
final class PostController
{
    public function show(PublicationSettings $settings, Publication $publication, string $slug): View
    {
        $post = Post::query()->whereBelongsTo($publication)->where('slug', $slug)->firstOrFail();
        abort_unless($post->isPublic(), 404);

        return view('posts.show', [
            'post' => $post,
            'publication' => $publication,
            'content' => RichContentRenderer::make()->customBlocks(MeetupCard::class)->fileAttachmentsDisk('local')->toHtml($post->content),
            'structuredData' => self::structuredData($settings->structured_data),
        ]);
    }

    /** The publisher's JSON-LD, written again so that no value of the editors' closes its script element. */
    private static function structuredData(?string $stored): ?HtmlString
    {
        $data = $stored === null ? null : json_decode($stored);

        return $data === null ? null : new HtmlString(json_encode($data, JSON_HEX_TAG | JSON_HEX_AMP | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR));
    }
}
