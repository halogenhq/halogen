<?php

declare(strict_types=1);

namespace App\Admin\Items;

use Halogen\Action\Input;

/** A guest speaker, who has no account. A meetup keeps its lineup in one column. */
final readonly class Speaker implements Input
{
    public function __construct(
        public string $name,
        public string $topic,
        public int $minutes = 0,
        public ?string $email = null,
        public bool $keynote = false,
        public ?string $github = null,
        public ?string $headshot = null,
    ) {}
}
