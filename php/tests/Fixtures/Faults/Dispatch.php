<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/** @property string $title */
final class Dispatch extends Model
{
    protected $table = 'posts';

    /** @return BelongsTo<Envoy, $this> */
    public function envoy(): BelongsTo
    {
        return $this->belongsTo(Envoy::class, 'author_id');
    }
}
