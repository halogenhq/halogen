<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Action\Input;

/** The issue that a select offers, and one by its number, which nothing checks. */
final readonly class MoveInput implements Input
{
    public function __construct(public ?int $issue_id, public ?int $number) {}
}
