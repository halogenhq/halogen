<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Agenda;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;

#[Guarded([])]
#[UsePolicy(TalkPolicy::class)]
class Talk extends Model
{
    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['is_remote' => 'boolean', 'fee' => 'integer', 'level' => Level::class, 'capacity' => 'integer', 'starts_at' => 'datetime'];
    }
}
