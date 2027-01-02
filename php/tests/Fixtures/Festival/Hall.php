<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\Hidden;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\SoftDeletes;

/**
 * @property int $id
 * @property string $name
 * @property string $email
 * @property string|null $plan
 * @property string|null $door_code
 * @property bool $is_guarded
 * @property int|null $band_id
 */
#[Guarded([])]
#[Hidden(['door_code', 'is_guarded'])]
#[UsePolicy(HallPolicy::class)]
final class Hall extends Model
{
    use SoftDeletes;

    protected $casts = ['is_guarded' => 'boolean'];

    /** @return BelongsTo<Band, $this> */
    public function band(): BelongsTo
    {
        return $this->belongsTo(Band::class);
    }
}
