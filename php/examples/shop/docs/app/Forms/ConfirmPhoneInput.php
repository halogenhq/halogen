<?php

declare(strict_types=1);

namespace Docs\Forms;

// #region forms/text-input/one-time-code-input-1
use Halogen\Action\Input;

final readonly class ConfirmPhoneInput implements Input
{
    public function __construct(public string $code) {}
}
// #endregion forms/text-input/one-time-code-input-1
