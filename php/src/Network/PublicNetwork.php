<?php

declare(strict_types=1);

namespace Halogen\Network;

use GuzzleHttp\Psr7\Uri;
use Illuminate\Http\Client\ConnectionException;
use InvalidArgumentException;
use Psr\Http\Message\UriInterface;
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
        $uri = self::parse($url);
        $host = self::hostOf($uri, $allowedHosts);
        if (self::isAddress($host) && ! self::isAllowed($host, $allowedHosts) && self::isSpecial($host)) {
            throw new AddressRefused(AddressProblem::NotPublic, "`{$url}` isn't a public address");
        }
        if ($uri->getUserInfo() !== '') {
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
        $uri = self::parse($url);
        $host = self::hostOf($uri, $allowedHosts);
        $options = ['allow_redirects' => false, 'proxy' => '', ...(self::isInternational($uri->getHost()) ? ['idn_conversion' => true] : [])];
        if (self::isAllowed($host, $allowedHosts)) {
            return $options;
        }
        if (! $this->dns->isPinned()) {
            throw new RuntimeException('Halogen has curl connect to the address that it checked: install the PHP extension ext-curl.');
        }
        $name = rtrim($host, '.');
        $addresses = self::isAddress($host) ? [$host] : $this->dns->addresses($name);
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
        $port = $uri->getPort() ?? 443;
        $pinned = implode(',', array_map(fn (string $address): string => str_contains($address, ':') ? "[{$address}]" : $address, $addresses));

        // A second lookup could answer with another address. Some versions of curl look a name up without its last dot.
        return [...$options, 'curl' => [CURLOPT_RESOLVE => array_map(fn (string $name): string => "{$name}:{$port}:{$pinned}", array_values(array_unique([$host, $name])))]];
    }

    // As the HTTP client reads the URL.
    private static function parse(string $url): UriInterface
    {
        try {
            return new Uri($url);
        } catch (InvalidArgumentException) {
            throw new AddressRefused(AddressProblem::NotUrl, "`{$url}` isn't a URL");
        }
    }

    /**
     * The host in the form that curl looks up, where an international name is in ASCII.
     *
     * @param  list<string>  $allowedHosts
     */
    private static function hostOf(UriInterface $uri, array $allowedHosts): string
    {
        $host = trim($uri->getHost(), '[]');
        if (self::isInternational($host)) {
            // The conversion that `idn_conversion` has the HTTP client make.
            $host = (string) idn_to_ascii($host, IDNA_DEFAULT, INTL_IDNA_VARIANT_UTS46);
        }
        if (! self::isAddress($host)) {
            if (preg_match('/(?:^|\.)(?:\d+|0x[0-9a-f]*)\.?$/iD', $host) === 1) {
                throw new AddressRefused(AddressProblem::NotPublic, "`{$uri}` writes its host as a number");
            }
            // curl decodes any other name, and pins none that starts with a hyphen.
            if (strlen($host) > 254 || preg_match('/^[a-z0-9_][a-z0-9_-]*(?:\.[a-z0-9_][a-z0-9_-]*)*\.?$/iD', $host) !== 1) {
                throw new AddressRefused(AddressProblem::NotUrl, "`{$uri}` isn't a URL with a host name");
            }
        }
        if ($uri->getScheme() !== 'https' && ! ($uri->getScheme() === 'http' && self::isAllowed($host, $allowedHosts))) {
            throw new AddressRefused(AddressProblem::NotHttps, "`{$uri}` isn't an HTTPS URL");
        }

        return $host;
    }

    private static function isInternational(string $host): bool
    {
        return preg_match('/[\x80-\xff]/', $host) === 1;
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
