<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Action\Input;

final readonly class PublicationData implements Input
{
    public function __construct(public string $name = '', public string $slug = '') {}
}
