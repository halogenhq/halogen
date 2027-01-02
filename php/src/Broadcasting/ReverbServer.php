<?php

declare(strict_types=1);

namespace Halogen\Broadcasting;

use Halogen\PanelDefinition;
use Halogen\Schema\Broadcasting;
use Illuminate\Support\Arr;

/**
 * The server that a panel's pages listen to, as the application's own broadcast connection names it.
 *
 * @internal
 */
final readonly class ReverbServer
{
    private function __construct(private string $key, private string $host, private int $port, private bool $isEncrypted) {}

    /** Null where the panel broadcasts nothing, or on a connection that no page listens to. */
    public static function of(PanelDefinition $panel): ?self
    {
        // `BROADCAST_CONNECTION=null` reads as no name.
        $name = $panel->isBroadcasting ? config('broadcasting.default') : null;
        $connection = is_string($name) ? Arr::get(config()->array('broadcasting.connections'), $name) : null;
        if (! is_array($connection) || ($connection['driver'] ?? null) !== 'reverb') {
            return null;
        }
        [$key, $host, $port] = [$connection['key'] ?? null, data_get($connection, 'options.host'), data_get($connection, 'options.port')];

        return is_string($key) && $key !== '' && is_string($host) && $host !== '' && is_numeric($port)
            ? new self($key, $host, (int) $port, data_get($connection, 'options.scheme', 'https') === 'https')
            : null;
    }

    public function origin(): string
    {
        return ($this->isEncrypted ? 'wss' : 'ws')."://{$this->host}:{$this->port}";
    }

    public function toSchema(string $authEndpoint): Broadcasting
    {
        return new Broadcasting($authEndpoint, $this->isEncrypted, $this->key, $this->host, $this->port);
    }
}
