<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;

/**
 * @property int $id
 * @property int|null $binder_id
 * @property string $name
 * @property string|null $label
 * @property bool $secret
 */
#[Guarded([])]
#[UsePolicy(ArchivePolicy::class)]
final class Binder extends Model
{
    /** @return HasMany<Binder, $this> */
    public function inner(): HasMany
    {
        return $this->hasMany(self::class);
    }

    /** @return HasMany<Paper, $this> */
    public function papers(): HasMany
    {
        return $this->hasMany(Paper::class);
    }
}
