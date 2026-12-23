<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lexicon;

use Illuminate\Database\Eloquent\Attributes\Unguarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;

/**
 * @property array<string, string>|null $summary
 * @property array<string, string>|null $body
 */
#[Unguarded]
#[UsePolicy(TermPolicy::class)]
class Term extends Model
{
    protected $casts = ['summary' => 'array', 'body' => 'array', 'is_featured' => 'boolean'];
}
