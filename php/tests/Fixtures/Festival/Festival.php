<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;

/**
 * @property int $id
 * @property string $title
 * @property string|null $programme
 * @property string|null $notes
 * @property int|null $minutes
 * @property list<array<string, mixed>> $speakers
 * @property list<array{type: string, data: array<string, mixed>}> $sections
 * @property list<array<string, mixed>> $contracts
 */
#[Guarded([])]
#[UsePolicy(FestivalPolicy::class)]
final class Festival extends Model
{
    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['speakers' => 'array', 'sections' => 'array', 'contracts' => 'array'];
    }

    /** @return HasMany<Slot, $this> */
    public function slots(): HasMany
    {
        return $this->hasMany(Slot::class);
    }

    /** @return BelongsToMany<Band, $this, Appearance> */
    public function bands(): BelongsToMany
    {
        return $this->belongsToMany(Band::class)->using(Appearance::class);
    }
}
