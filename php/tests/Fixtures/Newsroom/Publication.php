<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;

class Publication extends Model implements Tenant
{
    public function getRouteKeyName(): string
    {
        return 'slug';
    }

    public function tenantName(): string
    {
        return $this->name;
    }

    /** @return BelongsToMany<Editor, $this> */
    public function users(): BelongsToMany
    {
        return $this->belongsToMany(Editor::class, 'publication_user', 'publication_id', 'user_id');
    }
}
