<?php

declare(strict_types=1);

namespace Halogen\Health;

use Carbon\CarbonImmutable;
use Illuminate\Database\Eloquent\Model;

/**
 * A run of the checks, whose results laravel-health's history keeps one by one.
 *
 * @property int $id
 * @property CarbonImmutable $finished_at
 * @property RunStatus $status
 * @property string|null $problems The names of the checks that warned or failed.
 */
final class HealthRun extends Model
{
    protected $guarded = [];

    protected function casts(): array
    {
        return ['finished_at' => 'immutable_datetime', 'status' => RunStatus::class];
    }
}
