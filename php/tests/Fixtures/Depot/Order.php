<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Illuminate\Database\Eloquent\Attributes\Unguarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

#[Unguarded]
#[UsePolicy(OrderPolicy::class)]
class Order extends Model
{
    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['status' => OrderStatus::class, 'total' => 'integer', 'weight' => 'decimal:2', 'sent_on' => 'date', 'paid_at' => 'datetime', 'is_gift' => 'boolean', 'tags' => 'array'];
    }

    /** @return BelongsTo<Publication, $this> */
    public function publication(): BelongsTo
    {
        return $this->belongsTo(Publication::class);
    }

    /** @return BelongsTo<Issue, $this> */
    public function issue(): BelongsTo
    {
        return $this->belongsTo(Issue::class);
    }

    /** @return BelongsTo<Editor, $this> */
    public function packer(): BelongsTo
    {
        return $this->belongsTo(Editor::class);
    }
}
