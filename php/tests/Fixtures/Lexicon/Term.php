<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lexicon;

use Illuminate\Database\Eloquent\Attributes\Unguarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;

/**
 * @property array<string, string>|null $summary
 * @property array<string, string>|null $body
 */
#[Unguarded]
#[UsePolicy(TermPolicy::class)]
class Term extends Model
{
    protected $casts = ['summary' => 'array', 'body' => 'array', 'is_featured' => 'boolean'];

    /** @return BelongsTo<Term, $this> */
    public function main(): BelongsTo
    {
        return $this->belongsTo(self::class, 'main_id');
    }

    /** @return HasMany<Term, $this> */
    public function variants(): HasMany
    {
        return $this->hasMany(self::class, 'main_id');
    }
}
