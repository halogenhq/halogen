<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Tests\Fixtures\Models\Status;
use Illuminate\Database\Eloquent\Attributes\Unguarded;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

#[Unguarded]
#[UsePolicy(DeskPolicy::class)]
class Article extends Model
{
    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['status' => Status::class, 'featured' => 'boolean', 'printed_at' => 'datetime'];
    }

    /** @return BelongsTo<Issue, $this> */
    public function issue(): BelongsTo
    {
        return $this->belongsTo(Issue::class);
    }

    /** @return BelongsTo<Editor, $this> */
    public function author(): BelongsTo
    {
        return $this->belongsTo(Editor::class);
    }
}
