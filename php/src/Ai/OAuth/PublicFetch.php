<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use GuzzleHttp\Psr7\DroppingStream;
use GuzzleHttp\Psr7\Utils;
use Halogen\Network\AddressProblem;
use Halogen\Network\AddressRefused;
use Halogen\Network\PublicNetwork;
use Illuminate\Http\Client\ConnectionException;
use Illuminate\Http\Client\Factory;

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

    public function __construct(private Factory $http, private PublicNetwork $network) {}

    /**
     * @return array{body: array<string, mixed>, fresh: int} The document, and for how many seconds it's fresh.
     *
     * @throws FetchRefused
     * @throws FetchUnavailable
     */
    public function json(string $url, int $limit): array
    {
        $host = trim((string) parse_url($url, PHP_URL_HOST), '[]');
        if (parse_url($url, PHP_URL_SCHEME) !== 'https' || filter_var($host, FILTER_VALIDATE_IP) === false && ! self::isName($host)) {
            throw new FetchRefused("`{$url}` isn't an HTTPS URL of a plain host name");
        }
        try {
            $options = $this->network->options($url);
        } catch (AddressRefused $refused) {
            throw new FetchRefused($refused->problem === AddressProblem::NotPublic ? "`{$url}` resolves to a special-use address" : "`{$url}` isn't an HTTPS URL of a plain host name");
        } catch (ConnectionException $failure) {
            throw new FetchUnavailable("`{$url}` couldn't be reached", previous: $failure);
        }
        $kept = Utils::streamFor('');
        try {
            $response = $this->http
                ->withOptions([
                    ...$options,
                    'connect_timeout' => self::SECONDS,
                    'decode_content' => false,
                    // The transfer ends once it takes no more.
                    'sink' => new DroppingStream($kept, $limit + 1),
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

    /** Whether the name is plain, as `app.example` is: neither encoded nor international, and no number. */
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
