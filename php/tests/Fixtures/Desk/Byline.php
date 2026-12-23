<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Widgets\Context;
use Halogen\Widgets\CustomWidget;

final class Byline extends CustomWidget
{
    public function component(): string
    {
        return 'Byline';
    }

    public function content(Context $context): array
    {
        $post = $context->record(Post::class);

        return $post->title === 'Broken' ? throw new \RuntimeException('No byline.') : ['author' => $post->author?->name];
    }
}
