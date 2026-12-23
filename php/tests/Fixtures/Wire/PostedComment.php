<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Action\Input;

final readonly class PostedComment implements Input
{
    public function __construct(public int $post_id, public string $body) {}
}
