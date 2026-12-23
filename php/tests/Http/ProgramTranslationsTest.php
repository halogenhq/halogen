<?php

declare(strict_types=1);

use Halogen\Ai\AiAccess;
use Halogen\Api\Api;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Lexicon\Term;
use Halogen\Tests\Fixtures\Lexicon\TermResource;
use Halogen\Tests\Fixtures\Lexicon\TermTranslations;
use Halogen\Tests\WireTestCase;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Support\Facades\Route;

uses(WireTestCase::class);

/** Terms in English and Vietnamese, which programs read and write. */
function openTerms(bool $hasInfolist = true, bool $isTitledBySummary = false): string
{
    app()->bind(TermResource::class, fn () => new class($hasInfolist, $isTitledBySummary) extends TermResource
    {
        public function __construct(private readonly bool $hasInfolist, private readonly bool $isTitledBySummary) {}

        public function recordTitle(Columns $term): Column
        {
            return $this->isTitledBySummary ? $term->summary : parent::recordTitle($term);
        }

        public function table(Columns $term): Table
        {
            return $this->isTitledBySummary ? Table::make([TextColumn::make($term->name)->sortable()]) : parent::table($term);
        }

        public function api(Columns $term): ApiAccess
        {
            return ApiAccess::read()->create()->update();
        }

        public function ai(Columns $term): AiAccess
        {
            return AiAccess::read()->create()->update();
        }

        public function infolist(Columns $term): ?Infolist
        {
            return match (true) {
                ! $this->hasInfolist => null,
                $this->isTitledBySummary => Infolist::make([TextEntry::make($term->name)]),
                default => parent::infolist($term),
            };
        }
    });
    app()->register(new class(app()) extends PanelProvider
    {
        public function __construct(Application $app)
        {
            parent::__construct($app);
        }

        public function panel(): Panel
        {
            return Panel::make('vocabulary')->path('vocabulary')->renderer(PlainRenderer::class)->accessFor('open-admin')->accessTokens()->api(Api::make())->mcp(Mcp::make())
                ->contentLocale('en', 'English')->contentLocale('vi', 'Vietnamese')->translationDriver(TermTranslations::class)->resources([TermResource::class]);
        }
    });
    Route::getRoutes()->refreshNameLookups();
    foreach (['mark' => ['en' => 'A mark', 'vi' => 'Dấu'], 'loan' => ['en' => 'Zero cost', 'vi' => 'Bản mượn'], 'crate' => ['en' => 'Middle']] as $name => $summary) {
        Term::query()->create(['name' => $name, 'summary' => $summary]);
    }

    return WireTestCase::token(WireTestCase::editor('admin'), 'vocabulary');
}

it('lists, sorts and searches in the language that the URL names', function () {
    $token = openTerms();
    $names = fn (string $query): mixed => WireTestCase::wire($token, 'GET', "/vocabulary/api/terms?{$query}")->assertOk()->json('data.*.name');
    WireTestCase::wire($token, 'GET', '/vocabulary/api/terms?sort=summary')->assertOk()->assertJsonPath('data.*.summary', ['A mark', 'Middle', 'Zero cost']);
    WireTestCase::wire($token, 'GET', '/vocabulary/api/terms?sort=summary&locale=vi')->assertOk()->assertJsonPath('data.*.summary', ['Bản mượn', 'Dấu', 'Middle']);

    expect($names('sort=summary'))->toBe(['mark', 'crate', 'loan'])
        ->and($names('search=mượn&locale=vi'))->toBe(['loan'])
        ->and($names('search=mượn'))->toBe([])
        ->and($names('filter[summary]=vi'))->toBe(['crate']);
});

it('goes on from a page in its language alone', function () {
    $token = openTerms();
    foreach (range(1, 12) as $number) {
        Term::query()->create(['name' => "term {$number}", 'summary' => ['en' => sprintf('En %02d', $number), 'vi' => sprintf('Vi %02d', 99 - $number)]]);
    }
    $first = WireTestCase::wire($token, 'GET', '/vocabulary/api/terms?sort=summary&locale=vi&per_page=10')->assertOk();
    $next = $first->json('next_page_url');
    assert(is_string($next));
    expect($next)->toContain('locale=vi');
    $rest = WireTestCase::wire($token, 'GET', $next)->assertOk();
    $keys = array_map(data_get(...), [$first->json(), $rest->json()], ['data.*.id', 'data.*.id']);
    expect(array_merge(...array_map(fn (mixed $some): array => (array) $some, $keys)))->toEqualCanonicalizing(range(1, 15));
});

it('reads a record in one language, and every language where the form is what it reads', function () {
    $token = openTerms();
    WireTestCase::wire($token, 'GET', '/vocabulary/api/terms/1?locale=vi')->assertOk()->assertJsonPath('summary', 'Dấu');
    WireTestCase::wire($token, 'GET', '/vocabulary/api/terms/3?locale=vi')->assertOk()->assertJsonPath('summary', 'Middle');
});

it('names a record by its title in the language that the URL names', function () {
    $token = openTerms(isTitledBySummary: true);
    WireTestCase::wire($token, 'GET', '/vocabulary/api/terms/1?locale=vi')->assertOk()->assertJsonPath('summary', 'Dấu');
    WireTestCase::wire($token, 'GET', '/vocabulary/api/terms?locale=vi')->assertOk()->assertJsonPath('data.0', ['id' => 1, 'name' => 'mark']);
    tool($token, 'get-record', ['resource' => 'terms', 'key' => '1'], path: '/vocabulary/mcp?locale=vi')->assertJsonPath('result.structuredContent.title', 'Dấu');
    expect(partOf(openApi('vocabulary'), 'components', 'schemas', 'terms.record', 'properties', 'summary'))->toBe(['type' => ['string', 'null']]);
});

it('writes the languages that it is given, and answers a form in every language', function () {
    $token = openTerms(hasInfolist: false);
    WireTestCase::wire($token, 'GET', '/vocabulary/api/terms/1')->assertOk()->assertJsonPath('summary', ['en' => 'A mark', 'vi' => 'Dấu']);
    WireTestCase::wire($token, 'POST', '/vocabulary/api/terms', ['name' => 'own', 'summary' => ['en' => 'To hold', 'vi' => 'Giữ']])->assertCreated()->assertJsonPath('summary.vi', 'Giữ');
    WireTestCase::wire($token, 'POST', '/vocabulary/api/terms', ['name' => 'own', 'summary' => ['vi' => 'Giữ']])->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/summary/en']);
    WireTestCase::wire($token, 'PATCH', '/vocabulary/api/terms/3', ['summary' => ['vi' => 'Hộp']], ['If-Match' => '*'])->assertOk();
    expect(Term::query()->findOrFail(3)->summary)->toEqual(['en' => 'Middle', 'vi' => 'Hộp']);
});

it('describes a value for each language', function () {
    $token = openTerms(hasInfolist: false);
    $document = openApi('vocabulary');
    $summary = ['paths', '/terms', 'post', 'requestBody', 'content', 'application/json', 'schema', 'properties', 'summary'];
    $parameters = partOf($document, 'paths', '/terms', 'get', 'parameters');
    expect(membersOf($document, ...[...$summary, 'properties']))->toBe(['en', 'vi'])
        ->and(partOf($document, ...[...$summary, 'required']))->toBe(['en'])
        ->and(membersOf($document, 'components', 'schemas', 'terms.record', 'properties', 'summary', 'properties'))->toBe(['en', 'vi'])
        ->and(json_encode($parameters))->toContain('"locale"', '["en","vi"]')
        ->and(partOf(openApi('wire'), 'paths', '/articles', 'get', 'parameters'))->not->toContain('locale');

    $described = tool($token, 'describe-resources', ['resource' => 'terms'], path: '/vocabulary/mcp')->json('result.structuredContent.resources.0');
    expect(partOf($described, 'create', 'properties', 'summary', 'properties', 'vi', 'maxLength'))->toBe(20)
        ->and(partOf($described, 'create', 'properties', 'summary', 'required'))->toBe(['en'])
        ->and(partOf($described, 'filters', 'properties', 'summary', 'oneOf'))->toBe([['const' => 'en', 'title' => 'English'], ['const' => 'vi', 'title' => 'Vietnamese']]);
});

it("answers a tool in the language of the server's URL", function () {
    $token = openTerms();
    $summaries = fn (string $path, mixed $filters = new stdClass): mixed => tool($token, 'list-records', ['resource' => 'terms', 'sort' => 'summary', 'filters' => $filters], path: $path)->json('result.structuredContent.records.*.attributes.summary');

    expect($summaries('/vocabulary/mcp'))->toBe(['A mark', 'Middle', 'Zero cost'])
        ->and($summaries('/vocabulary/mcp?locale=vi'))->toBe(['Bản mượn', 'Dấu', 'Middle'])
        ->and($summaries('/vocabulary/mcp', ['summary' => 'vi']))->toBe(['Middle']);
});
