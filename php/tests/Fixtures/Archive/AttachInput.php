<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Action\Input;

final readonly class AttachInput implements Input
{
    /**
     * @param  list<string>  $scans
     * @param  array<string, string>  $names
     */
    public function __construct(public ?string $title, public ?string $cover, public array $scans = [], public array $names = []) {}
}
