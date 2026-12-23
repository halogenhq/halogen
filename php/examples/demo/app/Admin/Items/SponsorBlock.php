<?php

declare(strict_types=1);

namespace App\Admin\Items;

use Halogen\Action\Input;

final readonly class SponsorBlock implements Input
{
    public function __construct(public string $name, public string $url, public string $blurb, public ?string $logo = null) {}
}
