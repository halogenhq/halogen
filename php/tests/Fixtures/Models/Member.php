<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Models;

use Halogen\Tests\Fixtures\Policies\MemberPolicy;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;

#[UsePolicy(MemberPolicy::class)]
class Member extends Model
{
    /** @return array<string, string> */
    protected function casts(): array
    {
        return [
            'password' => 'hashed',
            'age' => 'integer',
            'subscribed' => 'boolean',
            'agreed' => 'boolean',
            'joined_at' => 'datetime',
            'renews_at' => 'datetime',
            'born_on' => 'date',
        ];
    }
}
