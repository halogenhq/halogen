<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use Halogen\Action\Input;

/** What a search engine shows of a post. */
final readonly class SearchListing implements Input
{
    public function __construct(
        public string $title,
        public string $slug,
        public ?string $description,
        public ?string $canonical_url,
    ) {}
}
