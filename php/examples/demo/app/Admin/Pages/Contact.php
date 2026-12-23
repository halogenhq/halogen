<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use Halogen\Action\Input;

/** How the newsroom reaches a staff member. */
final readonly class Contact implements Input
{
    public function __construct(
        public string $email,
        public ?string $timezone,
    ) {}
}
