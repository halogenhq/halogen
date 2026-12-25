<?php

declare(strict_types=1);

namespace App\Admin\Items;

// #region forms/repeater/7
use Halogen\Action\Input;

final readonly class Link implements Input
{
    public function __construct(
        public string $label,
        public string $url,
        public bool $new_tab = false,
    ) {}
}
// #endregion forms/repeater/7
