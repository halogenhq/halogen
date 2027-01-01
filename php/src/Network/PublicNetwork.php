<?php

declare(strict_types=1);

namespace Halogen\Network;

use Illuminate\Http\Client\ConnectionException;
use RuntimeException;
use Symfony\Component\HttpFoundation\IpUtils;

/**
 * Calls an address that a user typed, such as a webhook's, at public addresses alone. A host that the application allows
 * may be private and use `http`:
 *
 *     $network->check($url, $allowedHosts);
 *     Http::withOptions($network->options($url, $allowedHosts))->post($url, $body);
 */
final readonly class PublicNetwork
{
    // RFC 6890's, and the IPv6 ranges that embed an IPv4 address or translate to one.
    private const array SPECIAL = [
        '0.0.0.0/8', '10.0.0.0/8', '100.64.0.0/10', '127.0.0.0/8', '169.254.0.0/16', '172.16.0.0/12', '192.0.0.0/24', '192.0.2.0/24',
        '192.88.99.0/24', '192.168.0.0/16', '198.18.0.0/15', '198.51.100.0/24', '203.0.113.0/24', '224.0.0.0/4', '240.0.0.0/4',
        '::/96', '::ffff:0:0/96', '64:ff9b::/32', '100::/64', '2001::/23', '2001:db8::/32', '2002::/16', 'fc00::/7', 'fe80::/10', 'fec0::/10', 'ff00::/8',
    ];

    public function __construct(private Dns $dns) {}

    /**
     * Checks the address as it is typed, without a lookup of its host, which `options()` does before each request.
     *
     * @param  list<string>  $allowedHosts
     *
     * @throws AddressRefused
     */
    public function check(string $url, array $allowedHosts = []): void
    {
        $host = $this->hostOf($url, $allowedHosts);
        if (self::isAddress($host) && ! self::isAllowed($host, $allowedHosts) && self::isSpecial($host)) {
            throw new AddressRefused(AddressProblem::NotPublic, "`{$url}` isn't a public address");
        }
        if (parse_url($url, PHP_URL_USER) !== null || parse_url($url, PHP_URL_PASS) !== null) {
            throw new AddressRefused(AddressProblem::UserInfo, 'The address holds a user name or a password');
        }
    }

    /**
     * The options of Laravel's HTTP client for one request to the URL. It connects to the address that was checked, follows
     * no redirect and uses no proxy.
     *
     * @param  list<string>  $allowedHosts
     * @return array<string, mixed>
     *
     * @throws AddressRefused
     * @throws ConnectionException When the host has no address.
     */
    public function options(string $url, array $allowedHosts = []): array
    {
        $host = $this->hostOf($url, $allowedHosts);
        $options = ['allow_redirects' => false, 'proxy' => ''];
        if (self::isAllowed($host, $allowedHosts)) {
            return $options;
        }
        if (! $this->dns->isPinned()) {
            throw new RuntimeException('Halogen has curl connect to the address that it checked: install the PHP extension ext-curl.');
        }
        $addresses = self::isAddress($host) ? [$host] : $this->dns->addresses($host);
        if ($addresses === []) {
            throw new ConnectionException("No address of [{$host}] was found.");
        }
        // A host with a public and a private address is refused whole.
        if (array_any($addresses, self::isSpecial(...))) {
            throw new AddressRefused(AddressProblem::NotPublic, "`{$url}` resolves to an address that isn't public");
        }
        if (self::isAddress($host)) {
            return $options;
        }
        $port = parse_url($url, PHP_URL_PORT) ?? 443;
        $pinned = implode(',', array_map(fn (string $address): string => str_contains($address, ':') ? "[{$address}]" : $address, $addresses));

        // A second lookup could answer with another address.
        return [...$options, 'curl' => [CURLOPT_RESOLVE => ["{$host}:{$port}:{$pinned}"]]];
    }

    /** @internal Whether curl looks up the name as it is written: it decodes any other, and reads a number as an address. */
    public static function isName(string $host): bool
    {
        return strlen($host) <= 253 && preg_match('/^(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)*[a-z](?:[a-z0-9-]{0,61}[a-z0-9])?$/iD', $host) === 1;
    }

    /** @param list<string> $allowedHosts */
    private function hostOf(string $url, array $allowedHosts): string
    {
        $parts = parse_url($url);
        $host = trim($parts['host'] ?? '', '[]');
        if (! self::isAddress($host) && ! self::isName($host)) {
            throw preg_match('/(?:^|\.)(?:\d+|0x[0-9a-f]*)\.?$/iD', $host) === 1
                ? new AddressRefused(AddressProblem::NotPublic, "`{$url}` writes its host as a number")
                : new AddressRefused(AddressProblem::NotUrl, "`{$url}` isn't a URL with a plain host name");
        }
        $scheme = strtolower($parts['scheme'] ?? '');
        if ($scheme !== 'https' && ! ($scheme === 'http' && self::isAllowed($host, $allowedHosts))) {
            throw new AddressRefused(AddressProblem::NotHttps, "`{$url}` isn't an HTTPS URL");
        }

        return $host;
    }

    /** @param list<string> $allowedHosts */
    private static function isAllowed(string $host, array $allowedHosts): bool
    {
        return in_array(strtolower($host), array_map(strtolower(...), $allowedHosts), true);
    }

    private static function isAddress(string $host): bool
    {
        return filter_var($host, FILTER_VALIDATE_IP) !== false;
    }

    private static function isSpecial(string $address): bool
    {
        return IpUtils::checkIp($address, self::SPECIAL);
    }
}
