<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Illuminate\Database\Eloquent\Concerns\HasUlids;
use Illuminate\Support\Carbon;
use Laravel\Sanctum\PersonalAccessToken;

/**
 * A token of one of a panel's users, for their scripts and AI apps. It's Sanctum's in a table of its own, so a route of the
 * host's behind `auth:sanctum` takes none of the panel's tokens, and the panel none of the host's.
 *
 * @property string $id
 * @property string $panel
 * @property string $name
 * @property string $token
 * @property list<string> $abilities
 * @property list<string>|null $tenants
 * @property string $tokenable_type
 * @property int|string $tokenable_id
 * @property Carbon $expires_at
 * @property Carbon|null $last_used_at
 * @property Carbon $created_at
 */
final class AccessToken extends PersonalAccessToken
{
    use HasUlids;

    protected $table = 'halogen_access_tokens';

    protected $fillable = [];

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['tenants' => 'json'];
    }
}
