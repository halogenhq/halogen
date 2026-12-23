<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;

/**
 * @property int $id
 * @property string $name
 * @property bool $secret
 */
#[Guarded([])]
#[UsePolicy(FestivalPolicy::class)]
final class Band extends Model
{
    /** @return BelongsToMany<Festival, $this, Appearance> */
    public function festivals(): BelongsToMany
    {
        return $this->belongsToMany(Festival::class)->using(Appearance::class);
    }
}
