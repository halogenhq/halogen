<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\Action\Input;

final readonly class LinksOverview implements Input
{
    public function __construct(
        public string $link,
        public string $answer,
        public string $post_links,
        public int $kept,
    ) {}
}
