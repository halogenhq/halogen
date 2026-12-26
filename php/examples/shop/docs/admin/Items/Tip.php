<?php

declare(strict_types=1);

namespace App\Admin\Items;

// #region forms/repeater/9
use Halogen\Action\Input;

final readonly class Tip implements Input
{
    public function __construct(public string $text) {}
}
// #endregion forms/repeater/9
