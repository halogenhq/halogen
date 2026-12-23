<?php

declare(strict_types=1);

namespace App\Models;

// #region resources/record-stores/1
use Illuminate\Database\Eloquent\Model;

/**
 * A photo in the `products/` folder of the public disk, which has no table.
 *
 * @property string $name
 * @property int $size In bytes.
 */
final class ProductPhoto extends Model
{
    public $incrementing = false;

    protected $primaryKey = 'name';

    protected $keyType = 'string';
}
// #endregion resources/record-stores/1
