<?php

declare(strict_types=1);

namespace App\Models;

// #region resources/models/view
use Illuminate\Database\Eloquent\Model;

/**
 * @property string $country
 * @property int $customers
 */
final class CountryTotal extends Model
{
    public $incrementing = false;

    public $timestamps = false;

    protected $primaryKey = 'country';

    protected $keyType = 'string';
}
// #endregion resources/models/view
