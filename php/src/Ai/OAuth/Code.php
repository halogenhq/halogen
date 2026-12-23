<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Illuminate\Database\Eloquent\Concerns\HasUlids;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;

/**
 * An authorization code, which works once.
 *
 * @internal
 *
 * @property string $id
 * @property string $panel
 * @property string $user_type
 * @property int|string $user_id
 * @property string $oauth_client_id
 * @property string $resource
 * @property string $code_hash
 * @property string $redirect_uri
 * @property string $code_challenge
 * @property Carbon $expires_at
 */
final class Code extends Model
{
    use HasUlids;
    use HoldsGrant;

    public const null UPDATED_AT = null;

    protected $table = 'halogen_oauth_codes';

    protected $guarded = [];

    protected $casts = ['abilities' => 'json', 'tenants' => 'json', 'expires_at' => 'datetime'];
}
