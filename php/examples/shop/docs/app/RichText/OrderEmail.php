<?php

declare(strict_types=1);

namespace Docs\RichText;

// #region forms/rich-editor/13
use Halogen\Action\Input;

final readonly class OrderEmail implements Input
{
    public function __construct(public string $message) {}
}
// #endregion forms/rich-editor/13
