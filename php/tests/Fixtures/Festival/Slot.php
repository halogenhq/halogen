<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\Hidden;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;

/**
 * @property int $id
 * @property int $festival_id
 * @property string $title
 * @property int $minutes
 * @property string|null $room
 * @property string|null $poster
 * @property string|null $pin
 * @property bool $confirmed
 * @property bool $secret
 * @property int $position
 */
#[Guarded([])]
#[Hidden(['pin'])]
#[UsePolicy(SlotPolicy::class)]
final class Slot extends Model
{
    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['minutes' => 'integer', 'confirmed' => 'boolean', 'secret' => 'boolean'];
    }

    /** @return HasMany<Cue, $this> */
    public function cues(): HasMany
    {
        return $this->hasMany(Cue::class);
    }
}
