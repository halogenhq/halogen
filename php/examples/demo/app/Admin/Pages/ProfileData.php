<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use Halogen\Action\Input;

final readonly class ProfileData implements Input
{
    public function __construct(
        public string $name,
        public string $email,
        public ?string $avatar,
        public ?string $bio,
        public string $locale,
    ) {}
}
