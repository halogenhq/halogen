<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Models;

use Halogen\Tests\Fixtures\Enums\MeetupFormat;
use Halogen\Tests\Fixtures\Enums\MeetupLevel;
use Halogen\Tests\Fixtures\Policies\MemberPolicy;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Casts\AsEnumCollection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

/** @property Collection<int, MeetupLevel> $levels */
#[UsePolicy(MemberPolicy::class)]
class Meetup extends Model
{
    /** @return array<string, string> */
    protected function casts(): array
    {
        return [
            'format' => MeetupFormat::class,
            'levels' => AsEnumCollection::of(MeetupLevel::class),
            'seats' => 'integer',
            'rooms' => 'array',
            'is_free' => 'boolean',
            'topics' => 'array',
            'languages' => 'array',
            'tags' => 'array',
            'links' => 'array',
            'sponsors' => 'array',
            'noise' => 'integer',
            'ages' => 'array',
            'markup' => 'array',
            'party_at' => 'datetime',
            'starts_at' => 'datetime',
            'ends_at' => 'datetime',
        ];
    }
}
