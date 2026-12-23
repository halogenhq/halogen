<?php

declare(strict_types=1);

namespace App\Models;

use App\Stores\MediaStore;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;

/**
 * An image of the Media library, named by its file name. `MediaStore` reads it from the disk, and no table has it.
 *
 * @property string $name A random one as the rich editor stores it, until an editor names it for what it shows.
 * @property string $image Its path on the disk.
 * @property int $size In bytes.
 * @property Carbon $modified_at
 */
final class MediaFile extends Model
{
    public $incrementing = false;

    protected $primaryKey = 'name';

    protected $keyType = 'string';

    /** Whether an article shows the image, in which its delete would leave a hole. */
    public function isShown(): bool
    {
        return MediaStore::articlesShowing($this->name)->isNotEmpty();
    }

    protected function casts(): array
    {
        return ['size' => 'integer', 'modified_at' => 'datetime'];
    }
}
