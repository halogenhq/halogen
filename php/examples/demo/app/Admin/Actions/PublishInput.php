<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use Carbon\CarbonInterface;
use Halogen\Action\Input;

final readonly class PublishInput implements Input
{
    public function __construct(public ?CarbonInterface $published_at) {}
}
