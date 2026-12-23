<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Items;

use Halogen\Action\Input;

final readonly class Quote implements Input
{
    public function __construct(public ?string $text = null, public ?string $source = null) {}
}
