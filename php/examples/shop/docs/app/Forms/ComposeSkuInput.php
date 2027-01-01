<?php

declare(strict_types=1);

namespace Docs\Forms;

// #region forms/form-actions/input
use Halogen\Action\Input;

final readonly class ComposeSkuInput implements Input
{
    public function __construct(
        public string $department,
        public int $number,
    ) {}
}
// #endregion forms/form-actions/input
