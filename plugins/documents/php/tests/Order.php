<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;

/**
 * An order of the shop, which prints as an invoice.
 *
 * @property int $id
 * @property string $number
 * @property string $customer
 * @property string|null $email
 * @property string|null $locale
 */
#[UsePolicy(OrderPolicy::class)]
final class Order extends Model
{
    public $timestamps = false;

    protected $guarded = [];
}
