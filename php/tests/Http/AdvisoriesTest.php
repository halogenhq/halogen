<?php

declare(strict_types=1);

use Halogen\Doctor\Advisories;
use Halogen\Tests\DepotTestCase;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Http;

uses(DepotTestCase::class);

const PUBLISHED = 'https://api.github.com/repos/halogenhq/halogen/security-advisories?';

/** @return array<string, mixed> */
function publishedAs(string $id, string $ecosystem, ?string $name, ?string $range, ?string $patched): array
{
    return [
        'ghsa_id' => $id,
        'severity' => 'medium',
        'summary' => 'A list shows a title.',
        'html_url' => "https://github.com/halogenhq/halogen/security/advisories/{$id}",
        'vulnerabilities' => [['package' => ['ecosystem' => $ecosystem, 'name' => $name], 'vulnerable_version_range' => $range, 'patched_versions' => $patched]],
    ];
}

it('names the advisories whose range holds the version, from every page', function (string $version, array $fixed) {
    Http::preventStrayRequests()->fake([
        PUBLISHED.'per_page=100' => Http::response([
            publishedAs('GHSA-aaaa', 'composer', 'halogen/halogen', '>= 0.7.0, < 0.9.1', '0.9.1'),
            publishedAs('GHSA-bbbb', 'rust', 'halogen', '>= 0.1.0', null),
        ], headers: ['Link' => '<'.PUBLISHED.'before=1>; rel="prev", <'.PUBLISHED.'after=1>; rel="next"']),
        PUBLISHED.'after=1' => Http::response([
            publishedAs('GHSA-cccc', 'composer', 'halogen/halogen', '= 0.10.0', ''),
            publishedAs('GHSA-dddd', 'other', null, null, null),
        ]),
    ]);

    expect(array_column(app(Advisories::class)->of($version), 'fixed', 'id'))->toBe($fixed);
})->with([
    ['0.6.9', []],
    ['v0.7.0', ['GHSA-aaaa' => '0.9.1']],
    ['0.9.1-rc.1', ['GHSA-aaaa' => '0.9.1']],
    ['0.9.1', []],
    ['0.10.0', ['GHSA-cccc' => null]],
    ['dev-main', []],
]);

it('refuses a range that it cannot read', function () {
    Http::fake([PUBLISHED.'*' => Http::response([publishedAs('GHSA-aaaa', 'composer', 'halogen/halogen', 'before 0.3', null)])]);

    app(Advisories::class)->of('0.9.0');
})->throws(RuntimeException::class, "The versions that GHSA-aaaa affects can't be read: [before 0.3].");

it('says which version fixes an advisory', function () {
    $advisory = ['id' => 'GHSA-aaaa', 'severity' => 'medium', 'summary' => 'A list shows a title.', 'url' => 'https://github.com/a', 'fixed' => '0.9.1'];

    expect(Advisories::line('0.9.0', $advisory))->toBe('Halogen 0.9.0 has a medium severity advisory, GHSA-aaaa: A list shows a title. Update it to 0.9.1: https://github.com/a')
        ->and(Advisories::line('0.9.0', ['fixed' => null] + $advisory))->toContain('. No version fixes it yet: https://github.com/a');
});

it('asks GitHub only for the option, and fails where it refuses', function () {
    Http::preventStrayRequests()->fake([PUBLISHED.'*' => Http::sequence([
        Http::response([]),
        Http::response([]),
        Http::response(['message' => 'API rate limit exceeded for 192.0.2.1.'], 403),
    ])]);

    Artisan::call('halogen:doctor', ['--json' => true]);
    Http::assertNothingSent();
    expect(json_decode(Artisan::output(), true))->not->toHaveKey('advisories');

    Artisan::call('halogen:doctor', ['--json' => true, '--advisories' => true]);
    expect(json_decode(Artisan::output(), true))->toHaveKey('advisories', []);
    Http::assertSent(fn (Request $request): bool => $request->hasHeader('Accept', 'application/vnd.github+json') && ! $request->hasHeader('Authorization'));

    Artisan::call('halogen:doctor', ['--advisories' => true]);
    expect(Artisan::output())->toContain("is no release, so its advisories weren't checked.");

    expect(Artisan::call('halogen:doctor', ['--advisories' => true]))->toBe(1)
        ->and(Artisan::output())->toContain("The advisories of Halogen couldn't be fetched from GitHub", 'API rate limit exceeded');
});

it('sends the token of the environment', function () {
    Http::fake([PUBLISHED.'*' => Http::response([])]);
    putenv('GITHUB_TOKEN=a-token');

    try {
        app(Advisories::class)->of('0.9.0');
    } finally {
        putenv('GITHUB_TOKEN');
    }

    Http::assertSent(fn (Request $request): bool => $request->hasHeader('Authorization', 'Bearer a-token'));
});
