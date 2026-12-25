<?php

declare(strict_types=1);

namespace Halogen\Tags\Tests;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Spatie\Tags\HasTags;

/**
 * @property int $id
 * @property string $title
 */
#[UsePolicy(MeetupPolicy::class)]
final class Meetup extends Model
{
    use HasTags;

    public $timestamps = false;

    protected $guarded = [];
}
