<?php

declare(strict_types=1);

namespace Docs\Modals;

// #region actions/modals/4
use Halogen\Action\Input;

final readonly class AddPhotosInput implements Input
{
    /** @param list<string> $photos */
    public function __construct(public array $photos) {}
}
// #endregion actions/modals/4
