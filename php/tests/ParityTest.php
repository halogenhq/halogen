<?php

declare(strict_types=1);

use Carbon\CarbonImmutable;
use Halogen\Eloquent\Columns;
use Halogen\Form\ShownForm;
use Halogen\Http\ListTables;
use Halogen\Http\ResourceSchema;
use Halogen\Panel;
use Halogen\PanelDefinition;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Parity\Corpus;
use Halogen\Tests\Parity\Declarations;
use Halogen\Tests\Parity\Infolists;
use Halogen\Tests\Parity\Post;
use Halogen\Tests\Parity\Widgets;
use Halogen\Tests\TestCase;
use Halogen\Widgets\Context;
use Halogen\Widgets\Placement;
use Halogen\Widgets\Widget;
use Halogen\Widgets\WidgetProps;
use Illuminate\Auth\GenericUser;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Gate;

use function Halogen\Form\field;

uses(TestCase::class);

beforeEach(function () {
    app()->instance(PanelDefinition::class, Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->definition());
});

/**
 * What the builders give each case of a corpus file, after its accepted differences.
 *
 * @param  array<int, array<array-key, mixed>>  $built
 * @return array<string, array{expected: mixed, built: mixed}>
 */
function driftFrom(string $file, string $part, array $built): array
{
    $expected = array_map(fn (array $case): mixed => $case[$part], array_filter(Corpus::cases($file), fn (array $case): bool => isset($case[$part])));
    // Of the file's other cases, another test builds the part.
    $differences = Corpus::differences($expected, array_combine(array_keys($expected), $built));
    foreach (Corpus::accepted() as $accepted) {
        foreach ($accepted['file'] === $file ? $accepted['replace'] : [] as $pointer => $value) {
            // The pointers start at a case, whose part is what the builders give.
            $at = (string) preg_replace("#^/(\d+)/{$part}#", '/$1', $pointer);
            expect($differences)->toHaveKey($at)->and($differences[$at]['built'])->toEqual($value);
            unset($differences[$at]);
        }
    }

    return $differences;
}

it('builds each corpus file, or lists the phase that will', function () {
    $built = array_keys([...Declarations::forms(), ...Declarations::resources(), ...Infolists::whole(), ...Declarations::managers(), ...Widgets::files(), 'resource-names' => [], 'record-navigation' => [], 'open-to-ai' => [], 'dashboards' => [], 'tables' => []]);
    $missing = array_column(Corpus::missing(), 'file');

    expect(collect([...$built, ...$missing])->sort()->values()->all())->toBe(collect(Corpus::files())->sort()->values()->all())
        ->and(array_filter(Corpus::missing(), fn (array $entry): bool => preg_match('/^P\d+$/', $entry['phase']) !== 1))->toBe([]);
});

it('accepts a difference only with a note, in a file that it builds', function () {
    $built = array_keys([...Declarations::forms(), ...Declarations::resources(), ...Infolists::whole(), ...Declarations::managers(), ...Widgets::files()]);

    expect(array_filter(Corpus::accepted(), fn (array $entry): bool => trim($entry['note']) === '' || ! in_array($entry['file'], $built, true)))->toBe([]);
});

it('builds the forms of the corpus', function (string $file) {
    $forms = array_map(Corpus::form(...), Declarations::forms()[$file]);

    expect(driftFrom($file, 'form', $forms))->toBe([]);
})->with(array_values(array_diff(Corpus::files(), ['resource-names', 'record-navigation', 'open-to-ai', 'dashboards', 'tables', ...array_keys([...Declarations::resources(), ...Infolists::whole(), ...Declarations::managers(), ...Widgets::files()])], array_column(Corpus::missing(), 'file')))); // A relation needs the application, which starts after the data sets.

it('builds the forms of a file that holds lists or infolists too', function (string $file) {
    foreach (Declarations::partialForms()[$file] as $case => $form) {
        expect(Corpus::differences(Corpus::cases($file)[$case]['form'], Corpus::form($form)))->toBe([]);
    }
})->with(array_keys(Declarations::partialForms()));

it('builds the widgets of the corpus and their data', function (string $file) {
    $widgets = $data = [];
    foreach (Widgets::files()[$file] as $case) {
        // The corpus leaves out what each kind of widget gets on a page, its width and when it loads, and an icon's drawing is no builder's.
        $widgets[] = array_map(fn (Widget $widget): array => array_diff_key(
            Corpus::decode(WidgetProps::schema(new Placement($widget::class), $widget, new Context)),
            ['columnSpan' => true, 'whenVisible' => true],
        ), $case);
        $data[] = Corpus::decode(array_combine(
            array_map(fn (Widget $widget): string => $widget->name(), $case),
            array_map(fn (Widget $widget): array => array_diff_key(Corpus::decode($widget->data(new Context(filter: 'quarter'), request())), ['iconNodes' => true]), $case),
        ));
    }

    expect(driftFrom($file, 'widgets', $widgets))->toBe([])->and(driftFrom($file, 'data', $data))->toBe([]);
})->with(array_keys(Widgets::files()));

it('builds the infolists of the corpus', function (string $file) {
    expect(driftFrom($file, 'infolist', array_map(Corpus::infolist(...), Infolists::whole()[$file])))->toBe([]);
})->with(array_keys(Infolists::whole()));

it('builds the infolists of a file that holds forms or lists too', function (string $file) {
    foreach (Infolists::partial()[$file] as $case => $infolist) {
        expect(Corpus::differences(Corpus::cases($file)[$case]['infolist'], Corpus::infolist($infolist)))->toBe([]);
    }
})->with(array_keys(Infolists::partial()));

it('builds the plain entries beside a rich text', function () {
    $components = array_slice((array) data_get(Corpus::cases('entry-presentation'), '0.infolist.components'), 1);

    expect(Corpus::differences($components, Corpus::infolist(Infolists::presented())['components']))->toBe([]);
});

it('builds the conditions of the corpus', function () {
    $post = new Columns(Post::class);
    $conditions = [
        5 => field($post->reading_time)->gte(20),
        6 => field($post->fee)->lt(field($post->reading_time)),
        7 => field($post->title)->contains('Rust')->and(field($post->tags)->countGt(1)),
        8 => field($post->published_at)->gt(CarbonImmutable::parse('2026-01-01T07:00:00+07:00')),
        9 => field($post->title)->startsWith('Learning')->or(field($post->content)->filled()->not()),
    ];

    foreach ($conditions as $at => $condition) {
        $expected = data_get(Corpus::cases('conditions'), "0.form.components.{$at}.visibleWhen");
        expect(Corpus::differences($expected, Corpus::decode($condition)))->toBe([]);
    }
});

it('joins conditions of one kind, and takes back a negation', function () {
    $post = new Columns(Post::class);
    [$a, $b, $c] = [field($post->title)->filled(), field($post->slug)->blank(), field($post->embargo_on)->lte(CarbonImmutable::parse('2026-01-01T00:00:00+07:00'))];

    expect(Corpus::decode($a->and($b)->and($c)))->toEqual(Corpus::decode($a->and($b->and($c))))
        ->and(Corpus::decode($a->or($b)->and($c)))->toHaveKey('exprs.0.op', 'or')
        ->and($b->not()->not())->toEqual($b)
        ->and(Corpus::decode($c))->toMatchArray(['op' => 'lte', 'than' => ['value' => '2026-01-01']]);
});

it('builds the lists of the corpus', function (string $file) {
    // A relation manager sends the header's actions that its policy allows.
    Gate::before(fn (GenericUser $user): bool => true);
    Auth::setUser(new GenericUser(['id' => 1]));
    // The corpus names the record's title and lays the cards out as those of a resource without one. The icons' drawings are no builder's.
    $resources = array_map(
        fn ($resource) => [...array_diff_key(Corpus::decode(app(ResourceSchema::class)->of($resource, new ShownForm([], fn (): bool => true), app(ListTables::class)->of($resource))), ['iconNodes' => true]), 'recordTitleAttribute' => 'title'],
        Declarations::resources()[$file] ?? Declarations::managers()[$file](),
    );

    expect(driftFrom($file, 'resource', $resources))->toBe([]);
})->with(array_keys([...Declarations::resources(), ...Declarations::managers()]));

it('builds a resource of the corpus as it stands', function (string $file) {
    $declared = match ($file) {
        'resource-names' => Declarations::named(),
        'record-navigation' => Declarations::apart(),
        default => Declarations::open(),
    };
    $resource = Corpus::decode(app(ResourceSchema::class)->of($declared, new ShownForm([], fn (): bool => true), app(ListTables::class)->of($declared)));

    expect(driftFrom($file, 'resource', [array_diff_key($resource, ['iconNodes' => true])]))->toBe([]);
})->with(['resource-names', 'record-navigation', 'open-to-ai']);

it('builds the lists that count, poll and refresh, and that export and import', function () {
    Gate::before(fn (GenericUser $user): bool => true);
    Auth::setUser(new GenericUser(['id' => 1]));
    $built = [];
    foreach (Declarations::tables() as $at => $resource) {
        if ($at === 2) {
            app()->instance(PanelDefinition::class, Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->broadcasting()->definition());
        }
        $schema = (array) Corpus::decode(app(ResourceSchema::class)->of($resource, new ShownForm([], fn (): bool => true), app(ListTables::class)->of($resource)));
        // The case has neither the form that an import writes through nor what the export offers.
        $schema['form'] = $at === 2 ? data_get(Corpus::cases('tables'), '2.resource.form') : $schema['form'];
        $schema['table'] = array_diff_key((array) $schema['table'], ['exporter' => true]);
        $built[] = [...array_diff_key($schema, ['iconNodes' => true]), 'recordTitleAttribute' => 'title'];
    }

    expect(driftFrom('tables', 'resource', $built))->toBe([]);
});
