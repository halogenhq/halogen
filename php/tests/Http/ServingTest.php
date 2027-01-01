<?php

declare(strict_types=1);

use Halogen\Doctor\Checkup;
use Halogen\Doctor\Finding;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\I18n\FormattingLocale;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\DepotTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Lexicon\Term;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Context;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Route;
use Illuminate\Support\Facades\Storage;
use Illuminate\Testing\TestResponse;
use Inertia\Testing\AssertableInertia;

use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\put;
use function Pest\Laravel\withCookie;

uses(DepotTestCase::class);

/** @param Closure(Panel): mixed $set */
function glossary(Closure $set, string $id = 'glossary'): void
{
    app()->register(new class(app(), $set, $id) extends PanelProvider
    {
        /** @param Closure(Panel): mixed $set */
        public function __construct(Application $app, private readonly Closure $set, private readonly string $id)
        {
            parent::__construct($app);
        }

        public function panel(): Panel
        {
            $panel = Panel::make($this->id)->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([GlossaryResource::class]);
            ($this->set)($panel);

            return $panel;
        }
    }, force: true);
    Route::getRoutes()->refreshNameLookups();
}

/** @extends Halogen\Resource<Term> */
class GlossaryResource extends Resource
{
    protected string $model = Term::class;

    public function form(Columns $term): Form
    {
        return Form::make([TextInput::make($term->name)->required()]);
    }

    public function table(Columns $term): Table
    {
        return Table::make([TextColumn::make($term->name)]);
    }
}

beforeEach(function () {
    depot();
});

it('keeps the language that a user or a guest chooses', function () {
    /** @var list<array{int|string|null, string}> $saved */
    $saved = [];
    glossary(function (Panel $panel) use (&$saved) {
        $panel->locale('en')->locales(['en', 'vi'])->onLocaleChanged(function (Editor $user, string $locale) use (&$saved): void {
            $saved[] = [$user->id, $locale];
        });
    });
    $shared = wire(pageOf(get('/glossary/terms'))->props ?? null);
    expect(data_get($shared, 'panel.locales'))->toBe(['en', 'vi']);

    from('/glossary/terms')->put('/glossary/locale', ['locale' => 'vi'])->assertRedirect('/glossary/terms')->assertCookie('halogen_locale', 'vi');
    from('/glossary/terms')->put('/glossary/locale', ['locale' => 'fr'])->assertSessionHasErrors('locale')->assertCookieMissing('halogen_locale');
    from('/glossary/terms')->put('/glossary/locale?locale=vi')->assertSessionHasErrors('locale');
    expect($saved)->toBe([[Auth::id(), 'vi']]);

    expect(data_get(wire(pageOf(withCookie('halogen_locale', 'vi')->get('/glossary/terms'))->props ?? null), 'panel.locale'))->toBe('vi')
        ->and(data_get(wire(pageOf(withCookie('halogen_locale', 'fr')->get('/glossary/terms'))->props ?? null), 'panel.locale'))->toBe('en');

    Auth::logout();
    put('/glossary/locale', ['locale' => 'vi'])->assertRedirect()->assertCookie('halogen_locale', 'vi');
    expect($saved)->toHaveCount(1);
});

it('speaks English in a language without messages, which the doctor names', function () {
    glossary(fn (Panel $panel) => $panel->locale('pt_BR')->locales(['pt_BR', 'de', 'en']));
    $shared = fn (string $locale): mixed => data_get(wire(pageOf(withCookie('halogen_locale', $locale)->get('/glossary/terms'))->props ?? null), 'panel');

    expect(data_get($shared('pt-BR'), 'locale'))->toBe('pt-BR')
        ->and(data_get($shared('pt-BR'), 'locales'))->toBe(['pt-BR', 'de', 'en'])
        ->and(data_get($shared('de'), 'locale'))->toBe('de');
    /** @var string $catalog */
    $catalog = data_get($shared('de'), 'catalogUrl');
    get($catalog)->assertOk()->assertSee('"resources.created":"Created"', escape: false);

    $report = array_find(app(Checkup::class)->reports()['panels'], fn (array $report): bool => $report['id'] === 'glossary');
    expect(array_values(array_filter(array_map(fn (Finding $finding): string => $finding->text, $report['findings'] ?? []), fn (string $text): bool => str_contains($text, 'no messages'))))->toBe([
        "The panel's locale [de] has no messages: add them to `lang/de.json` with `halogen:lang de`, or with `translations('de', ...)`.",
        "The panel's locale [pt-BR] has no messages: add them to `lang/pt_BR.json` with `halogen:lang pt_BR`, or with `translations('pt-BR', ...)`.",
    ]);
});

it('names a translation that lost a placeholder in the doctor', function () {
    $path = Storage::fake('local')->path('es.json');
    File::put($path, (string) json_encode([
        'layout.back' => 'Volver a :titulo',
        'layout.environment' => 'Entorno: :name',
        'controls.results.one' => 'Un resultado',
        'controls.results.many' => 'Muchos resultados',
        'validation.unique' => ':Attribute ya existe.',
        'validation.attributes.name' => 'nombre',
    ]));
    glossary(fn (Panel $panel) => $panel->translations('es', $path));

    $report = array_find(app(Checkup::class)->reports()['panels'], fn (array $report): bool => $report['id'] === 'glossary');
    expect(array_values(array_filter(array_map(fn (Finding $finding): string => $finding->text, $report['findings'] ?? []), fn (string $text): bool => str_contains($text, 'translation of'))))->toBe([
        'The [es] translation of ":count results" lacks `:count`: "Muchos resultados".',
        'The [es] translation of "Back to :title" lacks `:title`: "Volver a :titulo".',
    ]);
});

it('counts no choice that the code states as a problem', function () {
    $added = function (Closure $set, string $id): int {
        $problems = fn (): int => app(Checkup::class)->reports()['problems'];
        $before = $problems();
        glossary($set, $id);

        return $problems() - $before;
    };
    $plain = $added(fn (Panel $panel) => $panel, 'plain');

    expect($added(fn (Panel $panel) => $panel->withoutHistoryEncryption()->allowPublicFilesDisk(), 'chosen'))->toBe($plain);
    Artisan::call('halogen:doctor');
    expect(Artisan::output())->toContain('withoutHistoryEncryption', 'allowPublicFilesDisk')
        ->and($added(fn (Panel $panel) => $panel->withoutHistoryEncryption()->locale('pt_BR'), 'unspoken'))->toBe($plain + 1);
});

it('writes numbers as the panel or the request says', function () {
    glossary(fn (Panel $panel) => $panel->formattingLocale('de-DE')->formattingLocaleUsing(fn (Request $request): ?string => $request->query('format'))
        ->middleware([ReadsFormat::class]));

    expect(data_get(wire(pageOf(get('/glossary/terms'))->props ?? null), 'panel.formattingLocale'))->toBe('de-DE')
        ->and(data_get(wire(pageOf(get('/glossary/terms?format=es-ES'))->props ?? null), 'panel.formattingLocale'))->toBe('es-ES');
    /** @var string $read */
    $read = app('read');
    expect($read)->toBe('es-ES')
        ->and(data_get(wire(pageOf(get('/glossary/terms?format=es_ES'))->props ?? null), 'panel.formattingLocale'))->toBe('es-ES')
        ->and(data_get(wire(pageOf(get('/glossary/terms?format=%3Cscript%3E'))->props ?? null), 'panel.formattingLocale'))->toBe('de-DE');
});

final class ReadsFormat
{
    public function handle(Request $request, Closure $next): mixed
    {
        app()->instance('read', FormattingLocale::current());

        return $next($request);
    }
}

it('leads from its own path to the page that it names', function () {
    glossary(fn (Panel $panel) => $panel->homeUrlUsing(fn (Editor $user): ?string => $user->role === 'admin' ? GlossaryResource::indexUrl() : null));
    get('/glossary')->assertRedirect('http://localhost/glossary/terms');
    depot('editor');
    get('/glossary')->assertOk();

    expect(fn () => Panel::make('x')->homeUrl('javascript:alert(1)'))->toThrow(InvalidArgumentException::class)
        ->and(fn () => Panel::make('x')->domain('https://x.test'))->toThrow(InvalidArgumentException::class)
        ->and(fn () => Panel::make('x')->errorNotification(422, 'No'))->toThrow(InvalidArgumentException::class);
});

it('answers on its host alone, and is linked to from another panel', function () {
    glossary(fn (Panel $panel) => $panel->domain('words.example.com')->path('/'), 'words');
    glossary(fn (Panel $panel) => $panel);
    $term = Term::query()->create(['name' => 'Dash']);

    get('http://localhost/terms')->assertNotFound();
    get('http://words.example.com/terms')->assertOk();
    get('http://localhost/glossary/terms')->assertOk();
    expect(GlossaryResource::indexUrl(panel: 'words'))->toBe('http://words.example.com/terms')
        ->and(GlossaryResource::editUrl($term, panel: 'words'))->toBe("http://words.example.com/terms/{$term->id}/edit")
        ->and(GlossaryResource::viewUrl($term, 'glossary'))->toBe("http://localhost/glossary/terms/{$term->id}")
        ->and(fn () => GlossaryResource::indexUrl(panel: 'nope'))->toThrow(LogicException::class);
});

it('words the failure of a save as the panel says', function () {
    glossary(fn (Panel $panel) => $panel->errorNotification(403, 'Ask the chief', 'She may change it.'));
    $term = Term::query()->create(['name' => 'Dash']);
    $headers = ['X-Inertia' => 'true', 'X-Inertia-Version' => version('glossary')];
    Gate::before(fn (Editor $user, string $ability): ?bool => $ability === 'update' ? false : null);

    from('/glossary/terms')->patch("/glossary/terms/{$term->id}", ['name' => 'Rule'], $headers)->assertRedirect('/glossary/terms')
        ->assertInertiaFlash('toasts.0.title', 'Ask the chief')->assertInertiaFlash('toasts.0.body', 'She may change it.');
    expect($term->refresh()->name)->toBe('Dash');

    glossary(fn (Panel $panel) => $panel->withoutErrorNotifications(), 'strict');
    from('/strict/terms')->patch("/strict/terms/{$term->id}", ['name' => 'Rule'], ['X-Inertia' => 'true', 'X-Inertia-Version' => version('strict')])->assertForbidden();
});

it('gives a failure of the server the ID that its lines in the log have', function () {
    config(['app.debug' => false]);
    Term::updating(fn (): never => throw new RuntimeException('the disk is full'));
    glossary(fn (Panel $panel) => $panel);
    glossary(fn (Panel $panel) => $panel->withoutErrorNotifications(), 'strict');
    $term = Term::query()->create(['name' => 'Dash']);
    $save = fn (string $panel, string $id): TestResponse => from("/{$panel}/terms")->patch("/{$panel}/terms/{$term->id}", ['name' => 'Rule'], ['X-Inertia' => 'true', 'X-Inertia-Version' => version($panel), 'X-Request-Id' => $id]);

    $save('glossary', 'edge-1.a:b_c')->assertRedirect('/glossary/terms')->assertHeader('X-Request-Id', 'edge-1.a:b_c')->assertInertiaFlash('toasts.0.requestId', 'edge-1.a:b_c');
    expect(Context::get('request_id'))->toBe('edge-1.a:b_c');

    $page = $save('strict', "forged\nline")->assertStatus(500);
    $id = $page->headers->get('X-Request-Id');
    expect($id)->toMatch('/\A[0-9a-f]{32}\z/')->and($page->json('props.requestId'))->toBe($id)->and(Context::get('request_id'))->toBe($id);

    get('/glossary/terms/0/edit', ['X-Request-Id' => 'edge-2'])->assertNotFound()->assertHeader('X-Request-Id', 'edge-2')->assertInertia(fn (AssertableInertia $page) => $page->missing('requestId'));
});
