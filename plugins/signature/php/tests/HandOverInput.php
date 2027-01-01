<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Halogen\Action\Input;
use Halogen\Signature\NewSignature;

final readonly class HandOverInput implements Input
{
    public function __construct(public NewSignature $receipt, public bool $late = false) {}
}
