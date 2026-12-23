<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\SoftDeletes;

/**
 * @property int $id
 * @property int $course_id
 * @property string $title
 */
#[Guarded([])]
#[UsePolicy(ExercisePolicy::class)]
final class Exercise extends Model
{
    use SoftDeletes;

    /** @return BelongsTo<Course, $this> */
    public function course(): BelongsTo
    {
        return $this->belongsTo(Course::class);
    }
}
