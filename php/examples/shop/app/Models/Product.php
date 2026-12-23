<?php

declare(strict_types=1);

namespace App\Models;

use App\Enums\ProductStatus;
use Database\Factories\ProductFactory;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;

/**
 * @property array<string, string>|null $summary
 * @property array{int, int}|null $stock_levels
 * @property array<string, string>|null $specifications
 * @property list<string>|null $colors
 * @property string|null $search_vector On PostgreSQL alone, once docs/database/samples adds it.
 */
final class Product extends Model
{
    /** @use HasFactory<ProductFactory> */
    use HasFactory;

    public function getRouteKeyName(): string
    {
        return 'slug';
    }

    /** @return BelongsTo<Category, $this> */
    public function category(): BelongsTo
    {
        return $this->belongsTo(Category::class);
    }

    /** @return BelongsToMany<Tag, $this, ProductTag> */
    public function tags(): BelongsToMany
    {
        return $this->belongsToMany(Tag::class)->using(ProductTag::class)->withPivot('curated');
    }

    /** @return HasMany<OrderItem, $this> */
    public function orderItems(): HasMany
    {
        return $this->hasMany(OrderItem::class);
    }

    protected function casts(): array
    {
        return [
            // #region forms/translatable-fields/model
            'summary' => 'array',
            // #endregion forms/translatable-fields/model
            'price' => 'decimal:2',
            'cost' => 'decimal:2',
            'stock' => 'integer',
            'stock_levels' => 'array',
            'status' => ProductStatus::class,
            'featured' => 'boolean',
            'images' => 'array',
            'colors' => 'array',
            'specifications' => 'array',
            'sale_price' => 'decimal:2',
            'sale_starts_at' => 'datetime',
            'sale_ends_at' => 'datetime',
        ];
    }
}
