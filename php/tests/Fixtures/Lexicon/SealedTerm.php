<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lexicon;

use Illuminate\Database\Eloquent\Attributes\Unguarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;

/** A term whose summary no page gets. */
#[Unguarded]
#[UsePolicy(TermPolicy::class)]
final class SealedTerm extends Term
{
    protected $table = 'terms';

    protected $hidden = ['summary'];
}
