<?php

declare(strict_types=1);

namespace Docs\Models;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;

/**
 * A buying guide on the store.
 *
 * @property list<array{text: string}> $tips
 * @property list<array{label: string, url: string, new_tab: bool}> $links
 */
final class Guide extends Model
{
    /** @return HasMany<GuideStep, $this> */
    public function steps(): HasMany
    {
        return $this->hasMany(GuideStep::class);
    }

    protected function casts(): array
    {
        return ['tips' => 'array', 'links' => 'array'];
    }
}
