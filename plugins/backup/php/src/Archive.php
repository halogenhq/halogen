<?php

declare(strict_types=1);

namespace Halogen\Backup;

use Carbon\CarbonImmutable;
use Halogen\Support\KeyedHash;
use Illuminate\Database\Eloquent\Model;

/**
 * An archive on a disk, which `Archives` reads.
 *
 * @property string $archive_id
 * @property string $name The file's name.
 * @property string $backup The backup's name, which is the directory of its archives.
 * @property string $disk
 * @property int $size
 * @property CarbonImmutable $made_at
 * @property bool $is_newest Whether it is the newest of its destination.
 */
final class Archive extends Model
{
    public $incrementing = false;

    protected $primaryKey = 'archive_id';

    protected $keyType = 'string';

    protected $guarded = [];

    /** Tells neither the disk nor the path, since a refused request keeps its address in the activity log. */
    public static function idOf(string $disk, string $path): string
    {
        return KeyedHash::of("{$disk}:{$path}");
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['size' => 'integer', 'made_at' => 'immutable_datetime', 'is_newest' => 'boolean'];
    }
}
