<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Halogen\PanelDefinition;
use Illuminate\Database\Eloquent\Concerns\HasUlids;
use Illuminate\Database\Eloquent\Model;

/**
 * A user as an identity provider names them, whatever their email address becomes.
 *
 * @internal
 *
 * @property string $user_type
 * @property int|string $user_id
 */
final class Identity extends Model
{
    use HasUlids;

    public const null UPDATED_AT = null;

    protected $table = 'halogen_oauth_identities';

    protected $guarded = [];

    /** @return array{identity_hash: string} */
    public static function named(PanelDefinition $panel, Assertion $assertion): array
    {
        return ['identity_hash' => Secret::hash(json_encode([$panel->id, $assertion->issuer, $assertion->tenant, $assertion->subject], JSON_THROW_ON_ERROR))];
    }

    public function user(): UserKey
    {
        return new UserKey($this->user_type, (string) $this->user_id);
    }
}
