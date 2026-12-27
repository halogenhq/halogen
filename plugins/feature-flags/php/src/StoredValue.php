<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Carbon\CarbonImmutable;
use Illuminate\Database\Eloquent\Model;

/**
 * What Pennant stored of a flag for one scope.
 *
 * @property string $id
 * @property string $flag
 * @property string $scope As Pennant stores it, such as `App\Models\User|42`.
 * @property string $holder The title of its record, or the scope where the user may not view the record or none is left.
 * @property string|null $holder_url
 * @property FlagState $state
 * @property string|null $value The JSON of a value that isn't on or off.
 * @property bool $is_changeable
 * @property CarbonImmutable|null $updated_at
 */
final class StoredValue extends Model
{
    public $incrementing = false;

    public $timestamps = false;

    protected $keyType = 'string';

    protected $guarded = [];

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['state' => FlagState::class, 'is_changeable' => 'boolean', 'updated_at' => 'immutable_datetime'];
    }
}
