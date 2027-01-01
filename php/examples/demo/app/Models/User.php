<?php

declare(strict_types=1);

namespace App\Models;

use App\Admin\PersonaRoles;
use App\Enums\Role;
use Halogen\Accounts\HasImpersonation;
use Halogen\Accounts\HasSocialLogin;
use Halogen\Accounts\MultiFactorAuthenticatable;
use Halogen\Accounts\SocialAccount;
use Halogen\Redirects\KeepsLinks;
use Halogen\Tenancy\HasDefaultTenant;
use Halogen\Tenancy\HasTenants;
use Illuminate\Contracts\Auth\MustVerifyEmail;
use Illuminate\Contracts\Translation\HasLocalePreference;
use Illuminate\Database\Eloquent\Attributes\Hidden;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Notifications\Notifiable;
use Illuminate\Support\Collection;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Str;
use Spatie\Permission\Traits\HasRoles;

/**
 * @implements HasDefaultTenant<Publication>
 * @implements HasTenants<Publication>
 */
#[Hidden(['password', 'remember_token'])]
final class User extends Authenticatable implements HasDefaultTenant, HasImpersonation, HasLocalePreference, HasSocialLogin, HasTenants, KeepsLinks, MustVerifyEmail
{
    use HasRoles;
    use MultiFactorAuthenticatable;
    use Notifiable;

    private const int MAX_DRAFTS = 20;

    protected static function booted(): void
    {
        self::updating(function (User $user): void {
            if ($user->isDirty('email') && ! $user->isDirty('email_verified_at')) {
                $user->email_verified_at = null;
            }
        });
        self::created(fn (User $user) => app(PersonaRoles::class)->follow($user));
        self::updated(function (User $user): void {
            $previous = $user->getOriginal('role');
            if ($user->wasChanged('role') && $previous instanceof Role) {
                app(PersonaRoles::class)->follow($user, $previous);
            }
        });
    }

    public function avatarUrl(): ?string
    {
        return $this->avatar === null ? null : Storage::disk('public')->url($this->avatar);
    }

    public function preferredLocale(): string
    {
        return $this->locale;
    }

    public function hasSecondFactor(): bool
    {
        return $this->app_authentication_secret !== null || $this->has_email_authentication || $this->halogen_passkeys !== null;
    }

    public function isAdmin(): bool
    {
        return $this->role === Role::Admin;
    }

    /** Staff log in with the GitHub account that verified their address. Only an admin's invitation opens an account. */
    public static function findForSocialLogin(SocialAccount $account): ?self
    {
        return $account->verifiedEmail === null ? null : self::query()->where('email', Str::lower($account->verifiedEmail))->first();
    }

    /** An admin sees the panel as a writer does who can't find their draft. */
    public function canImpersonate(): bool
    {
        return $this->isAdmin();
    }

    public function canBeImpersonated(): bool
    {
        return ! $this->isAdmin();
    }

    public function canKeepLinks(): bool
    {
        return $this->role->canEdit();
    }

    public function canReadLinks(): bool
    {
        return $this->role->canEdit() || $this->role === Role::Viewer;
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

    public function refuseAnotherDraft(): void
    {
        $drafts = $this->posts()->where('published', false)->count();
        abort_if($drafts >= self::MAX_DRAFTS, 409, __('You have :count drafts. Publish or delete one before starting another.', ['count' => $drafts]));
    }

    /**
     * Those of their posts that readers got in the last 90 days.
     *
     * @return HasMany<Post, $this>
     */
    public function recentPosts(): HasMany
    {
        return $this->posts()->where('published', true)->whereBetween('published_at', [now()->subDays(90), now()]);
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

    /** Gives a freelance writer's posts to an editor of each title, or to the first admin, before their account goes. */
    public function handOverPosts(): void
    {
        foreach ($this->posts()->distinct()->pluck('publication_id') as $title) {
            $heir = self::query()->where('role', Role::Editor)->whereRelation('publications', 'publications.id', $title)->oldest('id')->first()
                ?? self::query()->where('role', Role::Admin)->oldest('id')->firstOrFail();
            $this->posts()->where('publication_id', $title)->update(['user_id' => $heir->id]);
        }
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
            // The activity log masks what a model encrypts.
            'api_token' => 'encrypted',
            'role' => Role::class,
        ];
    }
}
