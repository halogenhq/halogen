<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Action\Input;

final readonly class Speaker implements Input
{
    public function __construct(
        public string $name,
        public ?string $topic = null,
        public ?int $minutes = null,
        public bool $keynote = false,
        public ?string $email = null,
        public ?string $photo = null,
        public ?string $photo_name = null,
    ) {}
}
