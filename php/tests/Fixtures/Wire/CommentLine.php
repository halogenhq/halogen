<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

final readonly class CommentLine
{
    public function __construct(public int $post_id, public string $said) {}
}
