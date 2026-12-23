<?php

declare(strict_types=1);

namespace Docs\Actions;

// #region actions/placing-actions/5
use Halogen\Action\Input;

final readonly class ChangeMyNameInput implements Input
{
    public function __construct(public string $name) {}
}
// #endregion actions/placing-actions/5
