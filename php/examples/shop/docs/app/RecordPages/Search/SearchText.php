<?php

declare(strict_types=1);

namespace Docs\RecordPages\Search;

use Halogen\Action\Input;

final readonly class SearchText implements Input
{
    public function __construct(public string $description) {}
}
