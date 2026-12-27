<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use GuzzleHttp\Psr7\DroppingStream;
use GuzzleHttp\Psr7\Utils;
use Illuminate\Http\Client\ConnectionException;
use Illuminate\Http\Client\Factory;
use RuntimeException;
use Symfony\Component\HttpFoundation\IpUtils;

/**
 * Reads JSON at a URL that anyone may send the server. It reaches public addresses over HTTPS alone, connects to the one
 * that it checked, follows no redirect, uses no proxy and reads a few kilobytes within seconds.
 *
 * @internal
 */
final readonly class PublicFetch
{
    private const int SECONDS = 5;

    // Whatever the document's Cache-Control says.
    private const int LEAST_FRESH = 300;

    private const int MOST_FRESH = 86400;

    private const int FRESH = 3600;

    // RFC 6890's, and the IPv6 ranges that embed an IPv4 address or translate to one.
    private const array SPECIAL = [
        '0.0.0.0/8', '10.0.0.0/8', '100.64.0.0/10', '127.0.0.0/8', '169.254.0.0/16', '172.16.0.0/12', '192.0.0.0/24', '192.0.2.0/24',
        '192.88.99.0/24', '192.168.0.0/16', '198.18.0.0/15', '198.51.100.0/24', '203.0.113.0/24', '224.0.0.0/4', '240.0.0.0/4',
        '::/96', '::ffff:0:0/96', '64:ff9b::/32', '100::/64', '2001::/23', '2001:db8::/32', '2002::/16', 'fc00::/7', 'fe80::/10', 'fec0::/10', 'ff00::/8',
    ];

    public function __construct(private Factory $http, private Dns $dns) {}

    /**
     * @return array{body: array<string, mixed>, fresh: int} The document, and for how many seconds it's fresh.
     *
     * @throws FetchRefused
     * @throws FetchUnavailable
     */
    public function json(string $url, int $limit): array
    {
        $parts = parse_url($url);
        $host = trim($parts['host'] ?? '', '[]');
        $isLiteral = filter_var($host, FILTER_VALIDATE_IP) !== false;
        if (($parts['scheme'] ?? '') !== 'https' || ! $isLiteral && ! self::isName($host)) {
            throw new FetchRefused("`{$url}` isn't an HTTPS URL of a plain host name");
        }
        if (! $this->dns->isPinned()) {
            throw new RuntimeException('Halogen reads the documents of AI clients and identity providers with curl: install the PHP extension ext-curl.');
        }
        $addresses = $isLiteral ? [$host] : $this->dns->addresses($host);
        if ($addresses === []) {
            throw new FetchUnavailable("`{$url}` couldn't be reached", previous: new RuntimeException("No address of [{$host}] was found."));
        }
        // A host with a public and a private address is refused whole.
        if (array_any($addresses, fn (string $address): bool => IpUtils::checkIp($address, self::SPECIAL))) {
            throw new FetchRefused("`{$url}` resolves to a special-use address");
        }
        $kept = Utils::streamFor('');
        try {
            $response = $this->http
                ->withOptions([
                    'allow_redirects' => false,
                    'connect_timeout' => self::SECONDS,
                    'decode_content' => false,
                    'proxy' => '',
                    // The transfer ends once it takes no more.
                    'sink' => new DroppingStream($kept, $limit + 1),
                    // A second lookup could answer with another address.
                    'curl' => $isLiteral ? [] : [CURLOPT_RESOLVE => ["{$host}:".($parts['port'] ?? 443).':'.implode(',', array_map(fn (string $address): string => str_contains($address, ':') ? "[{$address}]" : $address, $addresses))]],
                ])
                ->timeout(self::SECONDS)
                ->acceptJson()
                ->get($url);
        } catch (ConnectionException $failure) {
            // What the network said stays out of an answer that anyone may ask for.
            throw $kept->getSize() > $limit ? new FetchRefused("`{$url}` served more than {$limit} bytes") : new FetchUnavailable("`{$url}` couldn't be reached", previous: $failure);
        }
        if ($response->status() !== 200) {
            throw $response->serverError() ? new FetchUnavailable("`{$url}` answered {$response->status()}") : new FetchRefused("`{$url}` answered {$response->status()}, not 200");
        }
        $body = $response->body();
        if (strlen($body) > $limit) {
            throw new FetchRefused("`{$url}` served more than {$limit} bytes");
        }
        $document = json_decode($body, true);
        if (! is_array($document) || array_is_list($document)) {
            throw new FetchRefused("`{$url}` didn't serve a JSON object");
        }

        /** @var array<string, mixed> $document */
        return ['body' => $document, 'fresh' => self::freshness($response->header('Cache-Control'))];
    }

    /** Whether curl looks up the name as it is written: it decodes any other, and reads a number as an address. */
    public static function isName(string $host): bool
    {
        return strlen($host) <= 253 && preg_match('/^(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)*[a-z](?:[a-z0-9-]{0,61}[a-z0-9])?$/iD', $host) === 1;
    }

    private static function freshness(string $header): int
    {
        foreach (explode(',', strtolower($header)) as $directive) {
            [$name, $value] = [...explode('=', trim($directive), 2), ''];
            if ($name === 'no-store' || $name === 'no-cache') {
                return self::LEAST_FRESH;
            }
            if ($name === 'max-age' && ctype_digit(trim($value, '"'))) {
                $fresh = min(max((int) trim($value, '"'), self::LEAST_FRESH), self::MOST_FRESH);
            }
        }

        return $fresh ?? self::FRESH;
    }
}
