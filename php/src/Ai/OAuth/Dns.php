<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

/** @internal */
class Dns
{
    /** Whether a connection goes to the address that was checked, which only curl is told. */
    public function isPinned(): bool
    {
        return extension_loaded('curl');
    }

    /** @return list<string> Every address of the host, IPv4 and IPv6. */
    public function addresses(string $host): array
    {
        $records = @dns_get_record("{$host}.", DNS_A | DNS_AAAA) ?: [];

        return array_values(array_filter(array_map(fn (array $record): mixed => $record['ip'] ?? $record['ipv6'] ?? null, $records), is_string(...)));
    }
}
