<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Illuminate\Database\Eloquent\Concerns\HasUlids;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;

/**
 * An app that asks a panel's users for access.
 *
 * @internal
 *
 * @property string $id
 * @property string $client_hash
 * @property string $client_id The URL of its metadata document, or the ID that its registration gave it.
 * @property string $name
 * @property string|null $client_uri
 * @property string|null $logo_uri
 * @property list<string> $redirect_uris
 * @property bool $is_registered
 * @property Carbon $created_at
 */
final class Client extends Model
{
    use HasUlids;

    protected $table = 'halogen_oauth_clients';

    protected $guarded = [];

    protected $casts = ['redirect_uris' => 'json', 'is_registered' => 'boolean'];

    /** The host that the consent page shows beside the name that the client gives itself. */
    public function host(): string
    {
        return self::hostOf($this->is_registered ? $this->redirect_uris[0] ?? '' : $this->client_id);
    }

    public static function hostOf(string $url): string
    {
        return strtolower(parse_url($url, PHP_URL_HOST) ?: '');
    }
}
