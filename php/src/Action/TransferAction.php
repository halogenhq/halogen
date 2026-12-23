<?php

declare(strict_types=1);

namespace Halogen\Action;

/**
 * An action whose dialog has a URL of its own.
 *
 * @internal
 */
interface TransferAction extends Item
{
    public function builtin(): string;
}
