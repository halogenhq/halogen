<?php

declare(strict_types=1);

use Halogen\Action\ExportBulkAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Export\Exporter;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\InvalidDeclarations;
use Halogen\Panel;
use Halogen\PanelDefinition;
use Halogen\PanelProvider;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Testing\FakeTranslations;
use Halogen\Tests\DepotTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Lexicon\SealedTermResource;
use Halogen\Tests\Fixtures\Lexicon\SummarizedTermResource;
use Halogen\Tests\Fixtures\Lexicon\Term;
use Halogen\Tests\Fixtures\Lexicon\TermResource;
use Halogen\Tests\Fixtures\Lexicon\TermTranslations;
use Halogen\Widgets\Partition;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Route;
use Illuminate\Support\Facades\Storage;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(DepotTestCase::class);

/**
 * @param  (Closure(Panel): mixed)|null  $set
 * @param  class-string<\Halogen\Resource<*>>  $resource
 */
function lexicon(?Closure $set = null, string $resource = TermResource::class, string $id = 'lexicon'): void
{
    $set ??= fn (Panel $panel) => $panel->contentLocale('en', 'English')->contentLocale('vi', 'Vietnamese')->translationDriver(TermTranslations::class);
    app()->register(new class(app(), $set, $resource, $id) extends PanelProvider
    {
        /** @param class-string<\Halogen\Resource<*>> $resource */
        public function __construct(Application $app, private readonly Closure $set, private readonly string $resource, private readonly string $id)
        {
            parent::__construct($app);
        }

        public function panel(): Panel
        {
            $panel = Panel::make($this->id)->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([$this->resource]);
            ($this->set)($panel);

            return $panel;
        }
    }, force: true);
    Route::getRoutes()->refreshNameLookups();
}

/** @param array<string, string> $summary */
function newTerm(string $name, array $summary): Term
{
    return Term::query()->create(['name' => $name, 'summary' => $summary]);
}

/** @return TestResponse<Response> */
function translate(Term $term, mixed $summary): TestResponse
{
    return patchJson("/lexicon/terms/{$term->id}", ['name' => $term->name, 'summary' => $summary]);
}

/** @return list<string> */
function termsOf(string $query): array
{
    /** @var list<string> */
    return data_get(wire(propsOf(get("/lexicon/terms?{$query}"), 'ResourcesIndexProps')), 'records.data.*.name');
}

/**
 * The boot check's words for a panel.
 *
 * @param  class-string<\Halogen\Resource<*>>  $resource
 */
function lexiconFaults(?Closure $set, string $id, string $resource = TermResource::class): string
{
    lexicon($set, $resource, $id);
    config(['app.debug' => true]);
    app()->instance(PanelDefinition::class, app(Panels::class)->get($id));
    app()->forgetScopedInstances();
    try {
        app(PanelResources::class);

        return '';
    } catch (InvalidDeclarations $faults) {
        return $faults->getMessage();
    } finally {
        config(['app.debug' => false]);
    }
}

beforeEach(function () {
    depot();
});

it('writes the languages that a form sends, and keeps the others', function () {
    lexicon();
    $term = newTerm('Dash', ['en' => 'A mark', 'vi' => 'Dấu', 'fr' => 'Un trait']);

    translate($term, ['vi' => 'Dấu gạch'])->assertRedirect();
    expect($term->refresh()->summary)->toEqual(['en' => 'A mark', 'vi' => 'Dấu gạch', 'fr' => 'Un trait']);
    // A blank one goes, and one that the panel doesn't list is nobody's to write.
    translate($term, ['vi' => ' ', 'fr' => 'Faux'])->assertRedirect();
    expect($term->refresh()->summary)->toEqual(['en' => 'A mark', 'fr' => 'Un trait']);

    postJson('/lexicon/terms', ['name' => 'Colon', 'summary' => ['en' => 'Two dots', 'vi' => 'Hai chấm'], 'is_featured' => true])->assertValid();
    expect(Term::query()->where('name', 'Colon')->sole()->only('summary', 'is_featured'))->toEqual(['summary' => ['en' => 'Two dots', 'vi' => 'Hai chấm'], 'is_featured' => true]);
});

it('keeps the languages of a hidden column that the page shows empty', function (array $sent, array $kept) {
    lexicon(resource: SealedTermResource::class);
    $term = newTerm('Dash', ['en' => 'A mark', 'vi' => 'Dấu']);
    expect((array) data_get(wire(propsOf(get("/lexicon/terms/{$term->id}/edit"), 'ResourcesEditProps')), 'record.summary'))->toBe([]);

    patchJson("/lexicon/terms/{$term->id}", ['name' => 'Dash', 'summary' => $sent], ['If-Match' => '*'])->assertValid()->assertRedirect();
    expect($term->refresh()->summary)->toEqual($kept);
})->with([
    'none filled in' => [['en' => '', 'vi' => null], ['en' => 'A mark', 'vi' => 'Dấu']],
    'one filled in' => [['en' => 'A line', 'vi' => ''], ['en' => 'A line', 'vi' => 'Dấu']],
]);

it('finds a term by its text in the language of the page or in the main one', function () {
    $searched = new class extends TermResource
    {
        public function globalSearch(Columns $term): GlobalSearch
        {
            return GlobalSearch::make([$term->summary]);
        }
    };
    lexicon(resource: $searched::class);
    newTerm('Dash', ['en' => 'A mark', 'vi' => 'Dấu', 'fr' => 'Un trait']);
    $found = fn (string $search, string $locale): mixed => data_get(getJson('/lexicon/global-search?'.http_build_query(['search' => $search, 'locale' => $locale]))->assertOk()->json(), '*.results.*.title');

    expect($found('mark', 'en'))->toBe(['Dash'])->and($found('Dấu', 'vi'))->toBe(['Dash'])->and($found('mark', 'vi'))->toBe(['Dash'])
        ->and($found('Dấu', 'en'))->toBe([])
        // One that the panel doesn't list, and the names of the languages.
        ->and($found('trait', 'fr'))->toBe([])->and($found('vi', 'en'))->toBe([]);
});

it('makes the HTML of a translation safe, and searches its own column in the language', function () {
    $marked = new class extends TermResource
    {
        public function table(Columns $term): Table
        {
            return Table::make([TextColumn::make($term->name), TextColumn::make($term->summary)->translatable()->html()->searchableIndividually()]);
        }

        public function infolist(Columns $term): Infolist
        {
            return Infolist::make([TextEntry::make($term->summary)->translatable()->html()]);
        }
    };
    lexicon(resource: $marked::class);
    $term = newTerm('Dash', ['en' => '<b>A mark</b><script>alert(1)</script>', 'vi' => 'Dấu<img src=x onerror=alert(1)>']);

    foreach (['en', 'vi'] as $locale) {
        $row = data_get(wire(propsOf(get("/lexicon/terms?locale={$locale}"), 'ResourcesIndexProps')), 'records.data.0.summary');
        $page = data_get(wire(propsOf(get("/lexicon/terms/{$term->id}?locale={$locale}"), 'ResourcesViewProps')), 'record.summary');
        $html = json_encode([$row, $page], JSON_THROW_ON_ERROR);
        expect($html)->toContain($locale === 'en' ? 'A mark' : 'D')->and($html)->not->toContain('script')->and($html)->not->toContain('onerror');
    }
    expect(termsOf('locale=vi&search_columns[summary]='.urlencode('Dấu')))->toBe(['Dash'])->and(termsOf('locale=en&search_columns[summary]='.urlencode('Dấu')))->toBe([]);
});

it('shows the text of every language beside its field', function () {
    $beside = new class extends TermResource
    {
        public function form(Columns $term): Form
        {
            return Form::make([Textarea::make($term->summary)->translatable(), TextEntry::make($term->summary)->markdown()]);
        }
    };
    lexicon(resource: $beside::class);
    $term = newTerm('Dash', ['en' => 'A *mark*', 'vi' => 'Dấu']);
    $record = (array) data_get(wire(propsOf(get("/lexicon/terms/{$term->id}/edit"), 'ResourcesEditProps')), 'record');

    expect($record['summary'])->toBe(['en' => 'A *mark*', 'vi' => 'Dấu'])->and($record)->not->toHaveKey('$html');
});

it('checks each language under its own name', function () {
    lexicon();
    $term = newTerm('Dash', ['en' => 'A mark']);

    postJson('/lexicon/terms', ['name' => 'Colon'])->assertStatus(422)->assertExactJsonStructure(['message', 'errors' => ['summary.en']])
        ->assertJsonPath('errors', ['summary.en' => ['The summary (English) field is required.']]);
    postJson('/lexicon/terms', ['name' => 'Colon', 'summary' => ['vi' => str_repeat('a', 21)]])
        ->assertJsonPath('errors', ['summary.en' => ['The summary (English) field is required.'], 'summary.vi' => ['The summary (Vietnamese) field must not be greater than 20 characters.']]);
    translate($term, ['en' => ''])->assertJsonPath('errors', ['summary.en' => ['The summary (English) field is required.']]);
    translate($term, ['vi' => ['x']])->assertStatus(422)->assertJsonValidationErrors(['summary.vi']);
    translate($term, 'A mark')->assertStatus(422)->assertJsonValidationErrors(['summary']);
    expect($term->refresh()->summary)->toEqual(['en' => 'A mark']);

    $headers = ['Precognition' => 'true', 'Precognition-Validate-Only' => 'summary.vi'];
    postJson('/lexicon/terms', ['summary' => ['vi' => str_repeat('a', 21)]], $headers)->assertJsonPath('errors', ['summary.vi' => ['The summary (Vietnamese) field must not be greater than 20 characters.']]);
    postJson('/lexicon/terms', ['summary' => ['vi' => 'Dấu']], $headers)->assertNoContent();
});

it('reads the first language in a condition', function () {
    lexicon();
    // The switch of a term without an English summary is hidden, so its value isn't written.
    $term = newTerm('Dash', ['en' => 'A mark']);
    patchJson("/lexicon/terms/{$term->id}", ['name' => $term->name, 'summary' => ['vi' => 'Dấu'], 'is_featured' => true])->assertRedirect();
    expect($term->refresh()->is_featured)->toBeTrue();
    $blank = newTerm('Colon', ['vi' => 'Hai chấm']);
    patchJson("/lexicon/terms/{$blank->id}?_section=1", ['is_featured' => true])->assertRedirect();
    expect($blank->refresh()->is_featured)->toBeFalse();
});

it('starts a form with every language of the panel', function () {
    lexicon();
    $term = newTerm('Dash', ['vi' => 'Dấu', 'fr' => 'Un trait']);
    $props = wire(propsOf(get("/lexicon/terms/{$term->id}/edit"), 'ResourcesEditProps'));

    expect(data_get($props, 'record.summary'))->toBe(['vi' => 'Dấu'])
        ->and(data_get($props, 'resource.form.locales'))->toBe(['available' => [['code' => 'en', 'label' => 'English'], ['code' => 'vi', 'label' => 'Vietnamese']], 'active' => 'en'])
        ->and(data_get($props, 'resource.form.components.1.translatable'))->toBeTrue();
});

it('shows, sorts, searches and filters by the language of the page', function () {
    lexicon();
    newTerm('A', ['en' => 'zebra', 'vi' => 'Bút']);
    newTerm('B', ['en' => 'apple', 'vi' => 'an']);
    newTerm('C', ['en' => 'mango']);

    expect(termsOf('sort=summary'))->toBe(['B', 'C', 'A'])
        ->and(termsOf('sort=summary&locale=vi'))->toBe(['B', 'A', 'C'])
        ->and(termsOf('sort=-summary&locale=vi'))->toBe(['A', 'B', 'C'])
        ->and(termsOf('search=MANGO&locale=vi'))->toBe(['C'])
        ->and(termsOf('search=an&locale=en'))->toBe(['C'])
        ->and(termsOf('search=bút'))->toBe([])
        ->and(termsOf('filter[summary]=vi'))->toBe(['C'])
        ->and(termsOf('filter[summary]=xx'))->toHaveCount(3);

    $props = wire(propsOf(get('/lexicon/terms?locale=vi&sort=summary'), 'ResourcesIndexProps'));
    expect(data_get($props, 'query.locale'))->toBe('vi')
        ->and(data_get($props, 'resource.table.locales.active'))->toBe('en')
        ->and(data_get($props, 'records.data.*.summary'))->toBe(['an', 'Bút', 'mango'])
        ->and(data_get($props, 'records.data.2.$locales'))->toBe(['summary' => 'en'])
        ->and(data_get($props, 'records.data.0'))->not->toHaveKey('$locales')
        ->and(data_get($props, 'resource.table.filters.0.options'))->toBe(['en' => 'English', 'vi' => 'Vietnamese']);
});

it('shows an entry in the language of the page', function () {
    lexicon();
    $term = newTerm('Dash', ['en' => 'A mark']);
    $props = wire(propsOf(get("/lexicon/terms/{$term->id}?locale=vi"), 'ResourcesViewProps'));

    expect(data_get($props, 'record.summary'))->toBe('A mark')
        ->and(data_get($props, 'record.$locales'))->toBe(['summary' => 'en'])
        ->and(data_get($props, 'resource.infolist.locales.active'))->toBe('en');
});

it('exports and imports a column for each language', function () {
    lexicon();
    $term = newTerm('Dash', ['en' => 'A mark', 'vi' => 'Dấu', 'fr' => 'Un trait']);
    newTerm('Colon', ['vi' => 'Hai chấm']);
    $headers = ['X-Inertia' => 'true', 'X-Inertia-Version' => version('lexicon')];
    $answer = from('http://localhost/lexicon/terms')->post('/lexicon/terms/exports', ['query' => 'search=chấm&locale=vi'], $headers);
    expect(streamed($answer))->toBe([['Name', 'Summary (English)', 'Summary (Vietnamese)'], ['Colon', '', 'Hai chấm']]);

    $columns = data_get(wire(propsOf(get('/lexicon/terms'), 'ResourcesIndexProps')), 'resource.table.importer.columns');
    expect($columns)->toBe([
        ['label' => 'Name', 'name' => 'name', 'requiredMapping' => true],
        ['label' => 'Summary (English)', 'name' => 'summary_en', 'example' => 'A mark', 'requiredMapping' => true],
        ['label' => 'Summary (Vietnamese)', 'name' => 'summary_vi'],
    ]);
    $file = UploadedFile::fake()->createWithContent('terms.csv', "name,summary_en,summary_vi\nDash,A line,\nComma,A tail,Phẩy\nSlash,,Gạch\n");
    from('http://localhost/lexicon/terms')->post('/lexicon/terms/imports', ['file' => $file], $headers)->assertSessionHasNoErrors();
    work();
    expect($term->refresh()->summary)->toEqual(['en' => 'A line', 'fr' => 'Un trait'])
        ->and(Term::query()->where('name', 'Comma')->sole()->summary)->toEqual(['en' => 'A tail', 'vi' => 'Phẩy'])
        ->and(Term::query()->where('name', 'Slash')->exists())->toBeFalse();
});

it('copies every language of a record', function () {
    lexicon();
    $term = newTerm('Dash', ['en' => 'A mark', 'vi' => 'Dấu']);
    postJson("/lexicon/terms/{$term->id}/actions/replicate")->assertValid();
    expect(Term::query()->latest('id')->firstOrFail()->summary)->toEqual(['en' => 'A mark', 'vi' => 'Dấu']);
});

it('refuses translated fields that nothing reads', function () {
    expect(lexiconFaults(fn () => null, 'mute'))->toContain('form() [summary] is translated, and the panel names no language of its records.')->toContain('Add `translationDriver()` to the panel.');
    $wrong = new class extends TermResource
    {
        public function form(Columns $term): Form
        {
            return Form::make([
                TextInput::make($term->name)->requiredLocales('en'),
                Textarea::make($term->summary)->translatable()->requiredLocales('en', 'fr')->unique(),
                TextInput::make($term->body)->translatable(),
            ]);
        }
    };
    expect(lexiconFaults(null, 'wrong', $wrong::class))->toContain('requires the language [fr], which isn\'t one of the panel\'s.')
        ->toContain('form() [body] is translated, and TermTranslations doesn\'t know the column.')
        ->toContain('has requiredLocales() without translatable().')
        ->toContain("unique() and exists() can't compare a value across its languages.");
});

it('advises no index for the order of a translated column', function () {
    lexicon();
    Artisan::call('halogen:doctor', ['--json' => true]);

    $report = Artisan::output();
    expect($report)->toContain('"lexicon"')->and($report)->not->toContain('terms.summary');
});

it('orders a translated column whatever the case, as the pages beside a record do', function () {
    lexicon();
    $terms = array_map(fn (string $summary): Term => newTerm($summary, ['en' => $summary]), ['Zebra', 'apple', 'Mango', 'banana']);

    expect(termsOf('sort=summary&locale=en'))->toBe(['apple', 'banana', 'Mango', 'Zebra'])
        ->and(termsOf('sort=-summary&locale=en'))->toBe(['Zebra', 'Mango', 'banana', 'apple']);
    $beside = get("/lexicon/terms/{$terms[2]->id}/edit?list=".urlencode('sort=summary&locale=en'), [
        'X-Inertia' => 'true',
        'X-Inertia-Version' => version('lexicon'),
        'X-Inertia-Partial-Component' => 'Halogen/Resources/Edit',
        'X-Inertia-Partial-Data' => 'recordNavigation',
    ])->assertOk()->json('props.recordNavigation');
    expect(data_get($beside, 'position'))->toBe(3)
        ->and(data_get($beside, 'previous'))->toBe((string) $terms[3]->id)
        ->and(data_get($beside, 'next'))->toBe((string) $terms[0]->id);
});

it('refuses to page by cursor in the order of a translated column', function () {
    $resource = new class extends TermResource
    {
        public function table(Columns $term): Table
        {
            return Table::make([TextColumn::make($term->name)->translatable()->sortable()])->defaultSort($term->name)->cursorPaginate();
        }
    };
    app()->bind($resource::class, fn () => $resource);

    expect(lexiconFaults(null, 'lexicon', $resource::class))
        ->toContain("table(): [name] may hold null, which a list that pages by cursor can't sort by.")
        ->toContain("table(): defaultSort() may hold null, which a list that pages by cursor can't sort by.");
});

it('logs a change under its language, and puts one language back', function () {
    $kept = new class extends TermResource
    {
        public function isRestorable(): bool
        {
            return true;
        }

        public function slug(): string
        {
            return 'terms';
        }
    };
    lexicon(fn (Panel $panel) => $panel->contentLocale('en', 'English')->contentLocale('vi', 'Vietnamese')->translationDriver(TermTranslations::class)->activityLog(), $kept::class);
    $term = newTerm('Dash', ['en' => 'A mark', 'vi' => 'Dấu']);
    translate($term, ['en' => 'A line', 'vi' => 'Gạch'])->assertRedirect();
    translate($term, ['vi' => 'Gạch ngang'])->assertRedirect();
    $entries = fn (): mixed => get("/lexicon/terms/{$term->id}", [
        'X-Inertia' => 'true', 'X-Inertia-Version' => version('lexicon'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/View', 'X-Inertia-Partial-Data' => 'activity',
    ])->assertOk()->json('props.activity.data');

    expect(data_get($entries(), '0.changes.*.field'))->toBe(['summary.vi'])
        ->and(data_get($entries(), '1.changes.*.label'))->toBe(['Summary (English)', 'Summary (Vietnamese)'])
        ->and(data_get($entries(), '1.changes.0'))->toMatchArray(['old' => 'A mark', 'new' => 'A line', 'restorable' => true])
        ->and(data_get($entries(), '1.changes.0.component'))->not->toHaveKey('translatable');

    $url = data_get($entries(), '1.restoreUrl');
    assert(is_string($url));
    expect(getJson("{$url}?field=summary.vi")->assertOk()->json('changes.*.field'))->toBe(['summary.vi']);
    getJson("{$url}?field=name.vi")->assertUnprocessable();
    postJson($url, ['fields' => ['summary.vi']])->assertRedirect();
    expect($term->refresh()->summary)->toEqual(['en' => 'A line', 'vi' => 'Dấu']);
});

it('keeps the translations in the column with a fake in the place of the driver', function () {
    app()->instance(TermTranslations::class, FakeTranslations::make()->translates(Term::class, 'summary')->fallback('vi'));
    lexicon();
    $term = newTerm('Kerning', ['vi' => 'Khoảng cách chữ']);

    expect(get('/lexicon/terms')->assertOk()->inertiaProps('records.data.0.summary'))->toBe('Khoảng cách chữ');
    translate($term, ['en' => 'Letter spacing', 'vi' => ''])->assertRedirect();
    expect($term->refresh()->summary)->toBe(['en' => 'Letter spacing']);
});

it('names a record by its title in the language of the page', function (array $summary, string $title) {
    lexicon(resource: SummarizedTermResource::class);
    $main = newTerm('Dash', ['en' => 'A mark', 'vi' => 'Dấu']);
    $term = Term::query()->create(['name' => 'Hyphen', 'summary' => $summary, 'main_id' => $main->id]);

    $rows = array_column((array) data_get(wire(propsOf(get('/lexicon/terms?locale=vi'), 'ResourcesIndexProps')), 'records.data'), '$title', 'name');
    expect($rows['Hyphen'] ?? '')->toBe($title)
        ->and(data_get(wire(propsOf(get("/lexicon/terms/{$term->id}?locale=vi"), 'ResourcesViewProps')), 'record.$title'))->toBe($title)
        ->and(data_get(wire(propsOf(get("/lexicon/terms/{$term->id}/edit?locale=vi"), 'ResourcesEditProps')), 'record.$title'))->toBe($title);
    getJson("/lexicon/terms/{$main->id}/relations/variants/{$term->id}?locale=vi")->assertOk()->assertJsonPath('record.$title', $title);
})->with([
    'the shown language' => [['en' => 'A short mark', 'vi' => 'Dấu nối'], 'Dấu nối'],
    'the fallback' => [['en' => 'A short mark'], 'A short mark'],
    'neither' => [['fr' => 'Un trait'], ''],
]);

it('names a record by the same title in the rest of the panel', function () {
    lexicon(resource: SummarizedTermResource::class);
    $main = newTerm('Dash', ['en' => 'A mark', 'vi' => 'Dấu']);
    $term = Term::query()->create(['name' => 'Hyphen', 'summary' => ['en' => 'A short mark'], 'main_id' => $main->id]);

    expect(getJson('/lexicon/global-search?search=Dash&locale=vi')->assertOk()->json('0.results.0.title'))->toBe('Dấu')
        ->and(data_get(wire(propsOf(get("/lexicon/terms/{$term->id}/edit?locale=vi"), 'ResourcesEditProps')), 'optionLabels.main_id'))->toBe('Dấu')
        ->and(getJson('/lexicon/terms/fields/main_id/options?locale=vi')->assertOk()->json('*.label'))->toContain('Dấu');
});

it('names a record by the values that its form sends', function (array $filled, string $title) {
    $resource = new class extends TermResource
    {
        /** @var array<mixed> */
        public static array $filled = [];

        public function slug(): string
        {
            return 'terms';
        }

        public function recordTitle(Columns $term): Column
        {
            return $term->summary;
        }

        public function infolist(Columns $term): ?Infolist
        {
            return null;
        }

        public function mutateBeforeFill(Model $record, array $attributes): array
        {
            return ['summary' => self::$filled] + $attributes;
        }
    };
    $resource::$filled = $filled;
    lexicon(resource: $resource::class);
    $term = newTerm('Dash', ['en' => 'A mark', 'vi' => 'Dấu']);

    expect(data_get(wire(propsOf(get("/lexicon/terms/{$term->id}/edit?locale=vi"), 'ResourcesEditProps')), 'record.$title'))->toBe($title)
        ->and(data_get(wire(propsOf(get("/lexicon/terms/{$term->id}?locale=vi"), 'ResourcesViewProps')), 'record.$title'))->toBe($title);
})->with([
    'the shown language' => [['en' => 'A line', 'vi' => 'Gạch'], 'Gạch'],
    'the fallback' => [['en' => 'A line', 'vi' => ' '], 'A line'],
    'neither' => [[], ''],
]);

it('names a record by a title that its form has a field for only where the form shows it', function (string $column) {
    $resource = new class extends TermResource
    {
        public static string $column = 'name';

        public function slug(): string
        {
            return 'terms';
        }

        public function recordTitle(Columns $term): Column
        {
            return self::$column === 'name' ? $term->name : $term->summary;
        }

        public function form(Columns $term): Form
        {
            return Form::make([
                TextInput::make($term->name)->visibleFor(self::$column === 'name' ? 'proofread' : 'update'),
                Textarea::make($term->summary)->translatable()->visibleFor(self::$column === 'name' ? 'update' : 'proofread'),
            ]);
        }

        public function table(Columns $term): Table
        {
            return Table::make([TextColumn::make($term->is_featured)]);
        }

        public function infolist(Columns $term): ?Infolist
        {
            return null;
        }
    };
    $resource::$column = $column;
    lexicon(resource: $resource::class);
    $term = newTerm('Dash', ['en' => 'Dash']);

    foreach (['ResourcesEditProps' => '/edit', 'ResourcesViewProps' => ''] as $props => $page) {
        $record = data_get(wire(propsOf(get("/lexicon/terms/{$term->id}{$page}"), $props)), 'record');
        expect(array_intersect(['id', $column, '$title'], array_keys((array) $record)))->toBe(['id']);
    }
    expect(data_get(wire(propsOf(get('/lexicon/terms'), 'ResourcesIndexProps')), 'records.data.0.$title'))->toBe('Dash');
})->with(['name', 'summary']);

it('names a record by its title where the form has no field for it', function () {
    $resource = new class extends TermResource
    {
        public function slug(): string
        {
            return 'terms';
        }

        public function form(Columns $term): Form
        {
            return Form::make([Textarea::make($term->summary)->translatable()]);
        }
    };
    lexicon(resource: $resource::class);
    $term = newTerm('Dash', ['en' => 'A mark']);

    expect(data_get(wire(propsOf(get("/lexicon/terms/{$term->id}/edit"), 'ResourcesEditProps')), 'record.$title'))->toBe('Dash');
});

it('names a record by the title that its resource gives it, whatever the form shows', function () {
    $resource = new class extends TermResource
    {
        public function slug(): string
        {
            return 'terms';
        }

        public function recordTitleUsing(Model $record): string
        {
            return 'A term of the lexicon';
        }

        public function form(Columns $term): Form
        {
            return Form::make([TextInput::make($term->name)->visibleFor('proofread')]);
        }
    };
    lexicon(resource: $resource::class);
    $term = newTerm('Dash', []);

    expect(data_get(wire(propsOf(get("/lexicon/terms/{$term->id}/edit"), 'ResourcesEditProps')), 'record.$title'))->toBe('A term of the lexicon');
});

it('sorts and searches the options of a translated title as a translated column of the list', function () {
    lexicon(resource: SummarizedTermResource::class);
    newTerm('Dash', ['en' => 'Alpha', 'vi' => 'Zebra']);
    newTerm('Hyphen', ['en' => 'Zulu', 'vi' => 'bộ', 'fr' => 'Trait']);
    newTerm('Comma', ['en' => 'Beta']);
    $options = fn (string $query): mixed => getJson("/lexicon/terms/fields/main_id/options?locale=vi{$query}")->assertOk()->json('*.label');

    expect($options(''))->toBe(['bộ', 'Zebra', 'Beta'])
        ->and($options('&search=ZEB'))->toBe(['Zebra'])
        ->and($options('&search=bo'))->toBe(['bộ'])
        ->and($options('&search=beta'))->toBe(['Beta'])
        ->and($options('&search=trait'))->toBe([])
        ->and(getJson('/lexicon/global-search?search=beta&locale=vi')->assertOk()->json('0.results.*.title'))->toBe(['Beta'])
        ->and(getJson('/lexicon/global-search?search=trait&locale=vi')->assertOk()->json())->toBe([]);
});

it('groups the records by a related one in the order of its translated title', function () {
    lexicon(resource: SummarizedTermResource::class);
    foreach ([['en' => 'Alpha', 'vi' => 'Zebra'], ['en' => 'Zulu', 'vi' => 'anh'], ['en' => 'Beta']] as $summary) {
        Term::query()->create(['name' => 'Variant', 'main_id' => newTerm('Main', $summary)->id]);
    }

    expect(data_get(wire(propsOf(get('/lexicon/terms?group=main__summary&locale=vi'), 'ResourcesIndexProps')), 'groups.*.title'))->toBe(['anh', 'Zebra', 'Beta', null]);
});

it('shows, sorts and searches a translated column of a related record', function () {
    $resource = new class extends TermResource
    {
        public function slug(): string
        {
            return 'terms';
        }

        public function table(Columns $term): Table
        {
            return Table::make([
                TextColumn::make($term->name),
                TextColumn::relationship($term->main->summary)->sortable()->searchable()->searchableIndividually(), // @phpstan-ignore argument.type (the fixture casts the translations to an array)
                TextColumn::relationship($term->variants->summary)->searchable(), // @phpstan-ignore argument.type (the fixture casts the translations to an array)
            ]);
        }

        public function infolist(Columns $term): Infolist
        {
            return Infolist::make([
                TextEntry::relationship($term->main->summary), // @phpstan-ignore argument.type (the fixture casts the translations to an array)
                TextEntry::relationship($term->variants->summary), // @phpstan-ignore argument.type (the fixture casts the translations to an array)
            ]);
        }

        public function globalSearch(Columns $term): GlobalSearch
        {
            return GlobalSearch::make([$term->main->summary]);
        }
    };
    lexicon(resource: $resource::class);
    $names = [];
    foreach (['One' => ['en' => 'Alpha', 'vi' => 'Zebra'], 'Two' => ['en' => 'Zulu', 'vi' => 'bộ', 'fr' => 'Trait'], 'Three' => ['en' => 'Beta']] as $name => $summary) {
        $names[$name] = Term::query()->create(['name' => $name, 'summary' => ['vi' => "Gạch {$name}"], 'main_id' => newTerm("Main {$name}", $summary)->id]);
    }
    $terms = fn (string $query): array => array_column((array) data_get(wire(propsOf(get("/lexicon/terms?locale=vi{$query}"), 'ResourcesIndexProps')), 'records.data'), null, 'name');
    $column = 'main__summary';

    expect(array_column($terms("&sort={$column}"), $column, 'name'))->toMatchArray(['Two' => 'bộ', 'One' => 'Zebra', 'Three' => 'Beta'])
        ->and(array_slice(array_keys($terms("&sort={$column}")), 0, 2))->toBe(['Two', 'One'])
        ->and(array_slice(array_keys($terms("&sort=-{$column}")), 0, 2))->toBe(['One', 'Two'])
        ->and(array_keys($terms("&search_columns[{$column}]=ZEB")))->toBe(['One'])
        ->and(array_keys($terms("&search_columns[{$column}]=beta")))->toBe(['Three'])
        ->and(array_keys($terms("&search_columns[{$column}]=trait")))->toBe([])
        ->and(array_keys($terms('&search=zebra')))->toBe(['One'])
        ->and(array_keys($terms('&search=two')))->toBe(['Main Two'])
        ->and(data_get($terms(''), 'Main Two.variants__summary'))->toBe(['Gạch Two'])
        ->and(data_get(wire(propsOf(get("/lexicon/terms/{$names['Three']->id}?locale=vi"), 'ResourcesViewProps')), "record.{$column}"))->toBe('Beta')
        ->and(getJson('/lexicon/global-search?search=beta&locale=vi')->assertOk()->json('0.results.*.title'))->toBe(['Three'])
        ->and(lexiconFaults(null, 'checked', $resource::class))->not->toContain('holds JSON')
        ->and(lexiconFaults(null, 'selects', SummarizedTermResource::class))->not->toContain('holds JSON');
});

it('labels the groups of a partition in the language of the page', function () {
    lexicon(resource: SummarizedTermResource::class);
    foreach ([['en' => 'Alpha', 'vi' => 'Zebra'], ['en' => 'Zulu', 'vi' => 'bộ'], ['en' => 'Beta'], ['fr' => 'Trait']] as $summary) {
        Term::query()->create(['name' => 'Variant', 'main_id' => newTerm('Main', $summary)->id]);
    }
    request()->query->set('locale', 'vi');
    app()->instance(PanelDefinition::class, app(Panels::class)->get('lexicon'));

    $values = Partition::by(Term::query(), (new Columns(Term::class))->main->summary)->count();
    expect(array_column($values, 'label'))->toBe(['bộ', 'Zebra', 'Beta', ''])
        ->and(array_column($values, 'value'))->toEqual([1, 1, 1, 1]);
});

/** @return class-string<TermResource> Of a list whose translated columns are related ones alone. */
function relatedTerms(): string
{
    $resource = new class extends TermResource
    {
        public function slug(): string
        {
            return 'terms';
        }

        public function table(Columns $term): Table
        {
            return Table::make([
                TextColumn::make($term->name),
                TextColumn::relationship($term->main->summary)->sortable(), // @phpstan-ignore argument.type (the fixture casts the translations to an array)
                TextColumn::relationship($term->variants->summary), // @phpstan-ignore argument.type (the fixture casts the translations to an array)
            ])->toolbarActions([ExportBulkAction::make()]);
        }

        public function infolist(Columns $term): Infolist
        {
            return Infolist::make([TextEntry::relationship($term->main->summary)]); // @phpstan-ignore argument.type (the fixture casts the translations to an array)
        }

        public function export(Columns $term): Exporter
        {
            $exporter = Exporter::make();

            return config('lexicon.queued') === true ? $exporter->queued() : $exporter;
        }
    };

    return $resource::class;
}

it('offers the languages of a list and an infolist whose translated columns are related ones', function () {
    lexicon(resource: relatedTerms());
    $term = newTerm('Dash', ['en' => 'A mark']);

    expect(data_get(wire(propsOf(get('/lexicon/terms?locale=vi'), 'ResourcesIndexProps')), 'resource.table.locales.available.*.code'))->toBe(['en', 'vi'])
        ->and(data_get(wire(propsOf(get('/lexicon/terms?locale=vi'), 'ResourcesIndexProps')), 'query.locale'))->toBe('vi')
        ->and(data_get(wire(propsOf(get("/lexicon/terms/{$term->id}?locale=vi"), 'ResourcesViewProps')), 'resource.infolist.locales.available.*.code'))->toBe(['en', 'vi']);
});

it('exports the texts of related records in the language of the list', function (bool $isQueued) {
    config(['lexicon.queued' => $isQueued, 'queue.default' => 'database']);
    lexicon(fn (Panel $panel) => $panel->contentLocale('en', 'English')->contentLocale('vi', 'Vietnamese')->translationDriver(TermTranslations::class)->databaseNotifications(), relatedTerms());
    Storage::fake('local');
    foreach (['One' => ['en' => 'Alpha', 'vi' => 'Zebra'], 'Two' => ['en' => 'Zulu', 'vi' => 'anh']] as $name => $summary) {
        Term::query()->create(['name' => $name, 'main_id' => newTerm("Main {$name}", $summary)->id]);
    }
    $answer = from('http://localhost/lexicon/terms')->post('/lexicon/terms/exports', ['query' => 'locale=vi&sort=main__summary', 'columns' => ['name', 'main__summary']], ['X-Inertia' => 'true', 'X-Inertia-Version' => version('lexicon')]);
    if ($isQueued) {
        work();
    }
    $rows = $isQueued ? rowsOf((string) Storage::disk('local')->get(array_find(Storage::disk('local')->allFiles(), fn (string $file): bool => str_ends_with($file, '.csv')) ?? '')) : streamed($answer);

    expect(array_slice($rows, 1, 2))->toBe([['Two', 'anh'], ['One', 'Zebra']]);
})->with(['streamed' => false, 'queued' => true]);

it('leaves a related record without a text out of a list of them', function () {
    lexicon(resource: relatedTerms());
    $main = newTerm('Main', ['en' => 'A mark']);
    foreach ([['en' => 'Alpha'], ['fr' => 'Trait'], ['vi' => 'anh']] as $summary) {
        Term::query()->create(['name' => 'Variant', 'summary' => $summary, 'main_id' => $main->id]);
    }

    $rows = array_column((array) data_get(wire(propsOf(get('/lexicon/terms?locale=vi'), 'ResourcesIndexProps')), 'records.data'), null, 'name');
    expect(data_get($rows, 'Main.variants__summary'))->toEqualCanonicalizing(['Alpha', 'anh']);
});

it('leaves a related record without a value out of a list of them', function () {
    $resource = new class extends TermResource
    {
        public function slug(): string
        {
            return 'terms';
        }

        public function table(Columns $term): Table
        {
            return Table::make([TextColumn::make($term->name), TextColumn::relationship($term->variants->created_at)]);
        }
    };
    lexicon(resource: $resource::class);
    $main = newTerm('Main', ['en' => 'A mark']);
    foreach (['2026-10-05 08:00:00', null] as $at) {
        $variant = Term::query()->create(['name' => 'Variant', 'main_id' => $main->id]);
        Term::query()->whereKey($variant)->toBase()->update(['created_at' => $at]);
    }

    $rows = array_column((array) data_get(wire(propsOf(get('/lexicon/terms'), 'ResourcesIndexProps')), 'records.data'), null, 'name');
    expect(data_get($rows, 'Main.variants__created_at'))->toHaveCount(1);
});

it('refuses to search a related JSON column that the driver doesn\'t translate', function () {
    $list = new class extends TermResource
    {
        public function table(Columns $term): Table
        {
            return Table::make([TextColumn::make($term->name)])->searchable([$term->main->body]);
        }
    };
    $palette = new class extends TermResource
    {
        public function globalSearch(Columns $term): GlobalSearch
        {
            return GlobalSearch::make([$term->main->body]);
        }
    };

    expect(lexiconFaults(null, 'listed', $list::class))->toContain('searchable() [main.body] takes')->toContain('holds JSON')
        ->and(lexiconFaults(null, 'palette', $palette::class))->toContain('globalSearch() [main.body] takes')->toContain('holds JSON');
});
