<?php

declare(strict_types=1);

namespace App\Models;

use App\Enums\Role;
use Halogen\Tenancy\HasDefaultTenant;
use Halogen\Tenancy\HasTenants;
use Illuminate\Database\Eloquent\Attributes\Hidden;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Notifications\Notifiable;
use Illuminate\Support\Collection;

/**
 * @implements HasDefaultTenant<Publication>
 * @implements HasTenants<Publication>
 */
#[Hidden(['password', 'remember_token'])]
final class User extends Authenticatable implements HasDefaultTenant, HasTenants
{
    use Notifiable;

    public function isAdmin(): bool
    {
        return $this->role === Role::Admin;
    }

    public function panelTenants(): Collection
    {
        return $this->titles()->orderBy('name')->get();
    }

    public function canAccessTenant(Model $tenant): bool
    {
        return $this->titles()->whereKey($tenant->getKey())->exists();
    }

    /** The title that they joined first. */
    public function defaultTenant(): ?Model
    {
        return $this->titles()->orderBy('created_at')->orderBy('id')->first();
    }

    /**
     * An admin runs every title, whether or not it lists them.
     *
     * @return Builder<Publication>
     */
    private function titles(): Builder
    {
        $titles = Publication::query();

        return $this->isAdmin() ? $titles : $titles->whereRelation('users', 'users.id', $this->id);
    }

    /** @return HasMany<Post, $this> */
    public function posts(): HasMany
    {
        return $this->hasMany(Post::class);
    }

    /**
     * Those of their posts that readers got this quarter.
     *
     * @return HasMany<Post, $this>
     */
    public function postsThisQuarter(): HasMany
    {
        return $this->posts()->where('published', true)->whereBetween('published_at', [now()->startOfQuarter(), now()]);
    }

    /**
     * The posts that they review.
     *
     * @return HasMany<Post, $this>
     */
    public function reviewedPosts(): HasMany
    {
        return $this->hasMany(Post::class, 'reviewer_id');
    }

    /** @return BelongsToMany<Category, $this, Beat> */
    public function categories(): BelongsToMany
    {
        return $this->belongsToMany(Category::class)->using(Beat::class);
    }

    /** @return BelongsToMany<Publication, $this> */
    public function publications(): BelongsToMany
    {
        return $this->belongsToMany(Publication::class);
    }

    protected function casts(): array
    {
        return [
            'email_verified_at' => 'datetime',
            'password' => 'hashed',
            'role' => Role::class,
        ];
    }
}
