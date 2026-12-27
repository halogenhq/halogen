<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/**
 * @property int $id
 * @property string $title
 * @property int|null $meetup_id
 */
#[UsePolicy(MeetupPolicy::class)]
final class Talk extends Model
{
    public $timestamps = false;

    protected $guarded = [];

    /** @return BelongsTo<Meetup, $this> */
    public function meetup(): BelongsTo
    {
        return $this->belongsTo(Meetup::class);
    }
}
