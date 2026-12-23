<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/**
 * Its slug tells it from the others of its course alone.
 *
 * @property int $id
 * @property int $course_id
 * @property int|null $companion_id
 * @property string $slug
 * @property string $title
 * @property string|null $handout
 * @property bool $done
 * @property int $position
 */
#[Guarded([])]
#[UsePolicy(LessonPolicy::class)]
final class Lesson extends Model
{
    public function getRouteKeyName(): string
    {
        return 'slug';
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['done' => 'boolean'];
    }

    /** @return BelongsTo<Course, $this> */
    public function course(): BelongsTo
    {
        return $this->belongsTo(Course::class);
    }

    /** @return BelongsTo<Course, $this> */
    public function companion(): BelongsTo
    {
        return $this->belongsTo(Course::class, 'companion_id');
    }
}
