<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Input;
use Illuminate\Support\Carbon;

final readonly class PublishInput implements Input
{
    public function __construct(public ?Carbon $published_at, public string $title) {}
}
