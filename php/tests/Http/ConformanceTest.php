<?php

declare(strict_types=1);

use Halogen\Testing\CaseMatcher;
use Halogen\Testing\ContractValidator;
use Halogen\Testing\HalogenPage;
use Halogen\Testing\HttpCases;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\PanelTestCase;
use Illuminate\Routing\Events\RouteMatched;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Sleep;
use Illuminate\Testing\TestResponse;
use Inertia\Inertia;
use PHPUnit\Framework\AssertionFailedError;
use PHPUnit\Framework\SkippedTest;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

uses(PanelTestCase::class);

const CASES = __DIR__.'/../Fixtures/cases';

function persona(string $role): User
{
    return User::query()->where('role', $role)->oldest('id')->firstOrFail();
}

beforeEach(function () {
    Sleep::fake();
    foreach (['author' => 'An Pham (Author)', 'editor' => 'Ada Lovelace', 'proofreader' => 'Joan Clarke'] as $role => $name) {
        User::query()->create(['name' => $name, 'email' => "{$role}@example.com", 'password' => 'password', 'role' => $role]);
    }
});

it('runs a case through the pages and the writes of a resource', function () {
    HttpCases::read(CASES)->run('blog/writes', app(), persona(...));
});

it('says what differs', function () {
    $cases = HttpCases::read(CASES);

    expect($cases->only('blog')->names())->toBe(['blog/writes', 'blog/wrong'])->and($cases->except('blog')->names())->toBe([])
        ->and(fn () => $cases->run('blog/wrong', app(), persona(...)))->toThrow(AssertionFailedError::class, 'the component is Halogen/Dashboard, not Halogen/Resources/Index')
        ->and(fn () => $cases->run('blog/wrong', app(), persona(...)))->toThrow(AssertionFailedError::class, 'props.auth.user.name is "Ada Lovelace", not "Grace"');
});

it('skips a known missing case, and fails one that passes', function () {
    $cases = HttpCases::read(CASES)->knownMissing(CASES.'/known-missing.json');

    expect(fn () => $cases->run('blog/wrong', app(), persona(...)))->toThrow(SkippedTest::class);
    $file = tempnam(sys_get_temp_dir(), 'halogen');
    file_put_contents((string) $file, '{"missing":[{"case":"blog/writes","phase":"P0"}]}');
    try {
        expect(fn () => HttpCases::read(CASES)->knownMissing((string) $file)->run('blog/writes', app(), persona(...)))->toThrow(AssertionFailedError::class, 'take it off');
        file_put_contents((string) $file, '{"missing":[{"case":"blog/none","phase":"P0"}]}');
        expect(fn () => HttpCases::read(CASES)->knownMissing((string) $file))->toThrow(InvalidArgumentException::class, 'blog/none');
    } finally {
        unlink((string) $file);
    }
});

it('matches as the format says', function (string $want, string $actual, int $problems) {
    expect((new CaseMatcher)->problems(json_decode($want), json_decode($actual), 'json'))->toHaveCount($problems);
})->with([
    ['{"a":1}', '{"a":1.0}', 0],
    ['{"a":1}', '{"a":"1"}', 1],
    ['{"a":1}', '{"a":1,"b":2}', 1],
    ['{"a":1,"$etc":true}', '{"a":1,"b":2}', 0],
    ['{"a":"$absent"}', '{"a":null}', 1],
    ['{"a":"$any"}', '{}', 1],
    ['{"a":null}', '{"a":null}', 0],
    ['{}', '[]', 1],
    ['[1,2]', '[1]', 1],
    ['{"$contains":[{"a":1,"$etc":true}]}', '[{"a":2},{"a":1,"b":2}]', 0],
    ['{"$contains":[3]}', '[1,2]', 1],
    ['{"$capture":"token"}', 'null', 1],
]);

it('checks a page that the test reads', function () {
    actingAs(persona('editor'));
    $page = HalogenPage::from(get('/admin/posts'))->assertProp('records.total', 0)->assertMissingProp('records.nope');

    expect(fn () => $page->assertInvalid('title'))->toThrow(AssertionFailedError::class)
        ->and(fn () => HalogenPage::from(get('/vendor/halogen-plain/app.css')))->toThrow(AssertionFailedError::class);
});

it('lets the host share a prop of its own, and refuses a misspelled one of the page', function () {
    Event::listen(RouteMatched::class, fn () => Inertia::share('organization', ['name' => 'Acme']));
    actingAs(persona('editor'));
    $response = get('/admin/posts');
    $page = HalogenPage::from($response)->assertProp('organization.name', 'Acme');
    $misspelled = TestResponse::fromBaseResponse(new Response(str_replace('"canCreate":', '"canCraete":', (string) $response->getContent())));

    expect(ContractValidator::hostProps($page))->toBe(['organization'])
        ->and(fn () => HalogenPage::from($misspelled))->toThrow(AssertionFailedError::class, 'breaks the contract')
        ->and(fn () => HttpCases::read(CASES)->run('blog/writes', app(), persona(...)))->toThrow(AssertionFailedError::class, 'the page shares the prop organization');
});

it('checks the props of a partial reload alike', function (array $shared, string $props, int $problems) {
    $page = HalogenPage::read((string) json_encode(['component' => 'Halogen/Resources/Index', 'props' => json_decode($props), 'sharedProps' => $shared]));
    assert($page !== null);

    expect(ContractValidator::page($page, isPartial: true))->toHaveCount($problems);
})->with([
    'the page\'s' => [[], '{"canCreate":true,"widget:stats":{}}', 0],
    'the host\'s' => [['organization'], '{"organization":{"name":"Acme"}}', 0],
    'misspelled' => [['organization'], '{"organization":{},"canCraete":true}', 1],
    'shared under a name of the contract\'s' => [['auth'], '{"auth":{"user":null,"can":{}}}', 1],
]);

it('checks the declarations of a panel against its database', function () {
    PanelTestCase::assertPanelBoots();
});
