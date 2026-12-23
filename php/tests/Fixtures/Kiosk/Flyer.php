<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Kiosk;

use Illuminate\Database\Eloquent\Model;

/**
 * What another service prints, which no table of the database keeps.
 *
 * @property string $name
 * @property string $title
 * @property int $copies
 * @property string|null $photo
 * @property int $revision
 */
final class Flyer extends Model
{
    public $incrementing = false;

    protected $primaryKey = 'name';

    protected $keyType = 'string';

    protected $guarded = [];

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['copies' => 'integer', 'revision' => 'integer'];
    }
}
