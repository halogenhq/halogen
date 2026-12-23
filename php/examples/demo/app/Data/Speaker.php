<?php

declare(strict_types=1);

namespace App\Data;

use Halogen\Action\Input;

/** A guest of a meetup, as its `speakers` hold them. */
final readonly class Speaker implements Input
{
    public function __construct(
        public string $name,
        public string $topic,
        public int $minutes,
        public ?string $email = null,
        public ?string $github = null,
        public bool $keynote = false,
    ) {}
}
