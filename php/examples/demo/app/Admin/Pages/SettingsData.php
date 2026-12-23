<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use Halogen\Action\Input;

final readonly class SettingsData implements Input
{
    public function __construct(
        public string $site_name,
        public ?string $tagline,
        public string $contact_email,
        public bool $comments_enabled_by_default,
        public ?string $structured_data,
    ) {}
}
