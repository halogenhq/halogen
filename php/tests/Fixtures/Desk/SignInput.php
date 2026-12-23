<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Input;
use Halogen\Tests\Fixtures\Models\Status;
use Illuminate\Support\Carbon;

final readonly class SignInput implements Input
{
    public function __construct(
        public string $title,
        public ?int $author_id = null,
        public string $note = '',
        public ?Status $status = null,
        public ?Carbon $due = null,
    ) {}
}
