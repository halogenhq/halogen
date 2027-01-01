<?php

declare(strict_types=1);

namespace Halogen\Barcodes\Tests;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;

/**
 * @property int $id
 * @property string $name
 * @property string|null $barcode
 * @property string|null $sku
 * @property int $stock
 */
#[UsePolicy(ProductPolicy::class)]
final class Product extends Model
{
    public $timestamps = false;

    protected $guarded = [];

    protected function casts(): array
    {
        return ['stock' => 'integer'];
    }
}
