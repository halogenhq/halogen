<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Halogen\Ai\Server;
use Illuminate\Database\Eloquent\Concerns\HasUlids;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Support\Carbon;

/**
 * What a user lets a client do at one of the panel's servers.
 *
 * @internal
 *
 * @property string $id
 * @property string $panel
 * @property string $user_type
 * @property int|string $user_id
 * @property string $oauth_client_id
 * @property Server|null $server
 * @property string|null $issuer The identity provider that gave it, or null for the user's own.
 * @property Carbon $created_at
 * @property-read Client $client
 */
final class Consent extends Model
{
    use HasUlids;
    use HoldsGrant;

    protected $table = 'halogen_oauth_consents';

    protected $guarded = [];

    protected $casts = ['abilities' => 'json', 'tenants' => 'json', 'server' => Server::class];

    /** @return BelongsTo<Client, $this> */
    public function client(): BelongsTo
    {
        return $this->belongsTo(Client::class, 'oauth_client_id');
    }
}
