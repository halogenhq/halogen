<?php

declare(strict_types=1);

namespace App\Models;

use App\Enums\Amenity;
use Illuminate\Database\Eloquent\Casts\AsEnumCollection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Support\Collection;

/**
 * @property Collection<int, Amenity> $amenities
 * @property float|null $latitude
 * @property float|null $longitude
 */
final class Venue extends Model
{
    /** @return HasMany<Meetup, $this> */
    public function meetups(): HasMany
    {
        return $this->hasMany(Meetup::class);
    }

    protected function casts(): array
    {
        return [
            'capacity' => 'integer',
            'amenities' => AsEnumCollection::of(Amenity::class),
            'details' => 'array',
            'photos' => 'array',
            'latitude' => 'float',
            'longitude' => 'float',
        ];
    }
}
