<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Illuminate\Database\Eloquent\Concerns\HasUlids;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Support\Carbon;

/**
 * An access token and the refresh token that replaces it.
 *
 * @internal
 *
 * @property string $id
 * @property string $panel
 * @property string $user_type
 * @property int|string $user_id
 * @property string $oauth_client_id
 * @property string $resource The URL where it works (RFC 8707).
 * @property string $token_hash
 * @property string|null $refresh_hash
 * @property string|null $code_hash The code that it came from, over every refresh.
 * @property Carbon $expires_at
 * @property Carbon|null $refresh_expires_at
 * @property Carbon|null $revoked_at
 * @property-read Client|null $client
 */
final class Token extends Model
{
    use HasUlids;
    use HoldsGrant;

    public const null UPDATED_AT = null;

    protected $table = 'halogen_oauth_tokens';

    protected $guarded = [];

    protected $hidden = ['token_hash', 'refresh_hash', 'code_hash'];

    protected $casts = ['abilities' => 'json', 'tenants' => 'json', 'expires_at' => 'datetime', 'refresh_expires_at' => 'datetime', 'revoked_at' => 'datetime'];

    /** @return BelongsTo<Client, $this> */
    public function client(): BelongsTo
    {
        return $this->belongsTo(Client::class, 'oauth_client_id');
    }
}
