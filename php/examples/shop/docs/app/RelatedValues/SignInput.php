<?php

declare(strict_types=1);

namespace Docs\RelatedValues;

// #region extending/custom-components/action-upload
use Halogen\Action\Input;

final readonly class SignInput implements Input
{
    public function __construct(public string $signature) {}
}
// #endregion extending/custom-components/action-upload
