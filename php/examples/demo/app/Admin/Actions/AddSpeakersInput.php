<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use Halogen\Action\Input;

final readonly class AddSpeakersInput implements Input
{
    /** @param list<array{name: string, topic: string, minutes: int}> $speakers */
    public function __construct(public array $speakers) {}
}
