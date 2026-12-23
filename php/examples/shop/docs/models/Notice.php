<?php

declare(strict_types=1);

namespace App\Models;

use Illuminate\Database\Eloquent\Model;

/**
 * A notice on the storefront, which the website's own application keeps.
 *
 * @property string $key
 * @property string $body
 * @property int $revision
 */
final class Notice extends Model
{
    public $incrementing = false;

    protected $primaryKey = 'key';

    protected $keyType = 'string';

    protected function casts(): array
    {
        return ['revision' => 'integer'];
    }
}
