<?php

declare(strict_types=1);

use Carbon\CarbonImmutable;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Http\ListTable;
use Halogen\Http\ResourceSchema;
use Halogen\Schema\Absent;
use Halogen\Schema\CardRole;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\PhoneFormat;
use Halogen\Table\TextColumn;
use Halogen\Tests\Parity\Corpus;
use Halogen\Tests\Parity\Declarations;
use Halogen\Tests\Parity\Post;
use Halogen\Tests\TestCase;

use function Halogen\Form\field;

uses(TestCase::class);

/**
 * What the builders give each case of a corpus file, after its accepted differences.
 *
 * @param  array<int, array<array-key, mixed>>  $built
 * @return array<string, array{expected: mixed, built: mixed}>
 */
function driftFrom(string $file, string $part, array $built): array
{
    $expected = array_map(fn (array $case): mixed => $case[$part], array_filter(Corpus::cases($file), fn (array $case): bool => isset($case[$part])));
    $differences = Corpus::differences($expected, $built);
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
    $built = array_keys([...Declarations::forms(), ...Declarations::resources(), ...Declarations::infolists()]);
    $missing = array_column(Corpus::missing(), 'file');

    expect(collect([...$built, ...$missing])->sort()->values()->all())->toBe(collect(Corpus::files())->sort()->values()->all())
        ->and(array_filter(Corpus::missing(), fn (array $entry): bool => preg_match('/^P\d+$/', $entry['phase']) !== 1))->toBe([]);
});

it('accepts a difference only with a note, in a file that it builds', function () {
    $built = array_keys([...Declarations::forms(), ...Declarations::resources(), ...Declarations::infolists()]);

    expect(array_filter(Corpus::accepted(), fn (array $entry): bool => trim($entry['note']) === '' || ! in_array($entry['file'], $built, true)))->toBe([]);
});

it('builds the forms of the corpus', function (string $file) {
    $forms = array_map(Corpus::form(...), Declarations::forms()[$file]);

    expect(driftFrom($file, 'form', $forms))->toBe([]);
})->with(array_values(array_diff(Corpus::files(), array_keys([...Declarations::resources(), ...Declarations::infolists()]), array_column(Corpus::missing(), 'file')))); // A relation needs the application, which starts after the data sets.

it('builds the forms of a file whose other cases wait', function (string $file) {
    foreach (Declarations::partialForms()[$file] as $case => $form) {
        expect(Corpus::differences(Corpus::cases($file)[$case]['form'], Corpus::form($form)))->toBe([]);
    }
})->with(array_keys(Declarations::partialForms()));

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
    $resources = array_map(function ($resource) {
        $schema = Corpus::decode((new ResourceSchema)->of($resource, [], new ListTable($resource->resolveTable()->columns, [], null, null)));

        // Each list edits and deletes its records until a builder places the actions (T78.13).
        return [...$schema, 'table' => [...(array) $schema['table'], 'recordActions' => [], 'toolbarActions' => []]];
    }, Declarations::resources()[$file]);

    expect(driftFrom($file, 'resource', $resources))->toBe([]);
})->with(array_keys(Declarations::resources()));

it('builds the infolists of the corpus', function (string $file) {
    $infolists = array_map(fn (Infolist $infolist): array => Corpus::decode($infolist->toSchema($infolist->entries)), Declarations::infolists()[$file]);

    expect(driftFrom($file, 'infolist', $infolists))->toBe([]);
})->with(array_keys(Declarations::infolists()));

it('names a code and calls a phone number in a text column', function () {
    $post = new Columns(Post::class);
    $columns = [
        ['codes', 1, 1, TextColumn::make($post->category)->label('Country')->countryName()],
        ['codes', 1, 2, TextColumn::make($post->slug)->label('Time zone')->timeZoneName()],
        ['codes', 1, 3, TextColumn::make($post->status)->label('Currency')->currencyName()],
        ['phone-input', 3, 1, TextColumn::make($post->category)->label('Phone')->phone()],
        ['phone-input', 3, 2, TextColumn::make($post->slug)->label('Desk')->phone(PhoneFormat::National)],
    ];

    foreach ($columns as [$file, $case, $at, $column]) {
        $expected = (array) data_get(Corpus::cases($file), "{$case}.resource.table.columns.{$at}");
        $card = is_string($expected['card'] ?? null) ? CardRole::from($expected['card']) : Absent::Property;
        expect(Corpus::differences($expected, Corpus::decode($column->toSchema($card))))->toBe([]);
    }
});

it('formats a text column as the corpus does', function () {
    $post = new Columns(Post::class);
    $columns = [
        [0, 1, TextColumn::make($post->status)->badge()->colors(['draft' => Color::Gray, 'published' => Color::Success])->labels(['published' => 'Live'])],
        [0, 2, TextColumn::make($post->published_at)->dateTime()->sortable()->placeholder('Not yet')],
        [0, 3, TextColumn::make($post->created_at)->since()],
        [0, 4, TextColumn::make($post->embargo_on)->date()],
        [0, 5, TextColumn::make($post->fee)->money('USD')],
        [0, 6, TextColumn::make($post->reading_time)->numeric(0)->suffix(' min')],
        [1, 1, TextColumn::make($post->slug)->limit(20)->copyable()->color(Color::Primary)->icon(Icon::Link)->tooltip("The post's URL")],
        [1, 2, TextColumn::make($post->status)->prefix('Status: ')->default('draft')],
        [3, 1, TextColumn::make($post->slug)->toggleableHiddenByDefault()],
    ];

    foreach ($columns as [$case, $at, $column]) {
        $expected = (array) data_get(Corpus::cases('text-column'), "{$case}.resource.table.columns.{$at}");
        $card = is_string($expected['card'] ?? null) ? CardRole::from($expected['card']) : Absent::Property;
        expect(Corpus::differences($expected, Corpus::decode($column->toSchema($card))))->toBe([]);
    }

    $title = Corpus::decode(TextColumn::make($post->title)->lineClamp(2)->toSchema(Absent::Property));
    expect($title)->toMatchArray(array_intersect_key((array) data_get(Corpus::cases('text-column'), '0.resource.table.columns.0'), ['wrap' => true, 'lineClamp' => 2]));
});
