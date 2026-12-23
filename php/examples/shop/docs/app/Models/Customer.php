<?php

declare(strict_types=1);

namespace Docs\Models;

// #region resources/soft-deletes/1
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\SoftDeletes;

class Customer extends Model
{
    use SoftDeletes;
}
// #endregion resources/soft-deletes/1
