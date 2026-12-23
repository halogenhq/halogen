<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use Halogen\Action\Input;

final readonly class PublicationProfileData implements Input
{
    public function __construct(public string $name = '', public ?string $tagline = null, public ?string $logo = null, public ?string $color = null) {}
}
