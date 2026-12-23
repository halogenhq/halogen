<?php

declare(strict_types=1);

namespace App\Admin\Items;

use Halogen\Action\Input;

final readonly class StoryBlock implements Input
{
    public function __construct(public ?int $post_id, public string $title, public string $summary, public string $url) {}
}
