<?php

declare(strict_types=1);

namespace App\Models;

use App\Enums\ContactChannel;
use App\Enums\Newsletter;
use Database\Factories\CustomerFactory;
use Illuminate\Database\Eloquent\Casts\AsEnumCollection;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\HasManyThrough;
use Illuminate\Support\Collection;

/**
 * @property Collection<int, Newsletter>|null $newsletters
 * @property Collection<int, ContactChannel>|null $contact_channels
 * @property list<string>|null $tags
 */
final class Customer extends Model
{
    /** @use HasFactory<CustomerFactory> */
    use HasFactory;

    /** @return HasMany<Order, $this> */
    public function orders(): HasMany
    {
        return $this->hasMany(Order::class);
    }

    /** @return HasManyThrough<OrderItem, Order, $this> Every item the customer bought. */
    public function items(): HasManyThrough
    {
        return $this->hasManyThrough(OrderItem::class, Order::class);
    }

    protected function casts(): array
    {
        return [
            'birthday' => 'date',
            'newsletters' => AsEnumCollection::of(Newsletter::class),
            'discount' => 'integer',
            'tags' => 'array',
            'addresses' => 'array',
            'contact_channels' => AsEnumCollection::of(ContactChannel::class),
        ];
    }
}
