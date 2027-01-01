<?php

declare(strict_types=1);

namespace Halogen\Doctor;

use Illuminate\Http\Client\Factory;
use Illuminate\Support\Str;
use RuntimeException;

/**
 * Halogen's own advisories, as GitHub lists those that its repository published.
 *
 * @phpstan-type Advisory array{id: string, severity: string, summary: string, url: string, fixed: string|null}
 * @phpstan-type Published array{ghsa_id: string, severity: string, summary: string, html_url: string, vulnerabilities: list<array{package: array{ecosystem: string, name: string|null}, vulnerable_version_range: string|null, patched_versions: string|null}>}
 *
 * @internal
 */
final readonly class Advisories
{
    public const string URL = 'https://api.github.com/repos/halogenhq/halogen/security-advisories?per_page=100';

    public function __construct(private Factory $http) {}

    /**
     * Those that name the version of `halogen/halogen`, and none for a branch's, such as `dev-main`.
     *
     * @return list<Advisory>
     */
    public function of(string $version): array
    {
        $published = $this->published();
        if (! self::isRelease($version)) {
            return [];
        }
        $version = Str::chopStart($version, 'v');
        $found = [];
        foreach ($published as $advisory) {
            foreach ($advisory['vulnerabilities'] as $vulnerability) {
                ['ecosystem' => $ecosystem, 'name' => $name] = $vulnerability['package'];
                if ($ecosystem === 'composer' && $name === 'halogen/halogen' && self::holds($vulnerability['vulnerable_version_range'], $version, $advisory['ghsa_id'])) {
                    $found[] = [
                        'id' => $advisory['ghsa_id'],
                        'severity' => $advisory['severity'],
                        'summary' => $advisory['summary'],
                        'url' => $advisory['html_url'],
                        'fixed' => $vulnerability['patched_versions'] ?: null,
                    ];

                    break;
                }
            }
        }

        return $found;
    }

    public static function isRelease(string $version): bool
    {
        return preg_match('/^v?\d/', $version) === 1;
    }

    /** @param Advisory $advisory */
    public static function line(string $version, array $advisory): string
    {
        $fix = $advisory['fixed'] === null ? 'No version fixes it yet' : "Update it to {$advisory['fixed']}";

        return "Halogen {$version} has a {$advisory['severity']} severity advisory, {$advisory['id']}: ".Str::chopEnd($advisory['summary'], '.').". {$fix}: {$advisory['url']}";
    }

    /**
     * GitHub answers 60 requests an hour without a token for each address, which a CI's runners share.
     *
     * @return list<Published>
     */
    private function published(): array
    {
        $request = $this->http->accept('application/vnd.github+json')->throw();
        $token = (string) getenv('GITHUB_TOKEN');
        if ($token !== '') {
            $request->withToken($token);
        }
        $published = [];
        $url = self::URL;
        while ($url !== '') {
            $response = $request->get($url);
            /** @var list<Published> $page */
            $page = $response->json();
            $published = [...$published, ...$page];
            $url = Str::match('/<([^>]+)>; rel="next"/', $response->header('Link'));
        }

        return $published;
    }

    /** @param string|null $range Such as `>= 0.7.0, < 0.9.1`. */
    private static function holds(?string $range, string $version, string $id): bool
    {
        foreach ($range === null ? [] : explode(',', $range) as $bound) {
            if (preg_match('/^\s*([<>]=?|=)\s*(\d\S*)\s*$/', $bound, $parts) !== 1) {
                throw new RuntimeException("The versions that {$id} affects can't be read: [{$range}].");
            }
            if (! version_compare($version, $parts[2], $parts[1])) {
                return false;
            }
        }

        return true;
    }
}
