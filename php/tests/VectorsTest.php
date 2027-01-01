<?php

declare(strict_types=1);

use Carbon\CarbonImmutable;
use Halogen\Accounts\AccountThrottle;
use Halogen\Accounts\UserAgent;
use Halogen\ActivityLog\LoggedEvent;
use Halogen\Appearance\BrandIcon;
use Halogen\DashboardLayouts\Arrangement;
use Halogen\DashboardLayouts\PlacedWidget;
use Halogen\Files\FileLinks;
use Halogen\Files\FileType;
use Halogen\Form\Condition;
use Halogen\Form\FieldStates;
use Halogen\Form\FormValues;
use Halogen\Icons\IconSearch;
use Halogen\Icons\IconSet;
use Halogen\RichContent\MergeTags;
use Halogen\Schema\Absent;
use Halogen\Schema\ActivityKind;
use Halogen\Schema\DateRange;
use Halogen\Schema\Expr;
use Halogen\Schema\FieldBase;
use Halogen\Support\AbilityName;
use Halogen\Support\Codes;
use Halogen\Support\Name;
use Halogen\Support\PhoneNumbers;
use Halogen\Support\StoredName;
use Halogen\Table\DecimalAverage;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Contract\Definitions;
use Halogen\Tests\Contract\Reader;
use Halogen\Widgets\StatDays;
use Halogen\Widgets\StatRange;
use Illuminate\Support\Arr;

/** @return array<string, mixed> */
function vectors(string $file): array
{
    /** @var array<string, mixed> */
    return json_decode((string) file_get_contents(Contract::root()."/conformance/vectors/{$file}.json"), true, flags: JSON_THROW_ON_ERROR);
}

/** @return Closure(): iterable<string, array{array<string, mixed>}> */
function vectorCases(string $file, string $list, string $label): Closure
{
    return function () use ($file, $list, $label): iterable {
        /** @var list<array<string, mixed>> $cases */
        $cases = vectors($file)[$list];
        foreach ($cases as $index => $case) {
            yield $index.' '.mb_strimwidth((string) json_encode($case[$label], JSON_UNESCAPED_UNICODE), 0, 90, '...') => [$case];
        }
    };
}

function condition(mixed $expr): Expr|Absent
{
    if ($expr === null) {
        return Absent::Property;
    }
    $condition = Reader::read('Expr', json_decode((string) json_encode($expr)));
    assert($condition instanceof Expr);

    return $condition;
}

/** @return list<string> */
function moments(CarbonImmutable ...$moments): array
{
    return array_map(fn (CarbonImmutable $moment): string => $moment->utc()->format('Y-m-d\TH:i:s\Z'), array_values($moments));
}

/**
 * @param  list<string|array{name: string, hiddenByDefault?: bool}>  $widgets
 * @return list<PlacedWidget>
 */
function declaredWidgets(array $widgets): array
{
    return array_map(fn (string|array $widget): PlacedWidget => is_string($widget) ? new PlacedWidget($widget) : new PlacedWidget($widget['name'], isHidden: $widget['hiddenByDefault'] ?? false), $widgets);
}

/**
 * @param  list<array<string, mixed>>  $widgets
 * @return list<PlacedWidget>
 */
function storedWidgets(array $widgets): array
{
    return array_values(array_filter(array_map(PlacedWidget::read(...), $widgets)));
}

it('derives a wire ID, a title, a slug and the labels', function (array $case) {
    /** @var array{name: string} $case */
    $name = new Name($case['name']);

    expect([
        'name' => $case['name'],
        'id' => $name->id(),
        'title' => $name->title(),
        'slug' => $name->slug(),
        'modelLabel' => $name->modelLabel(),
        'pluralModelLabel' => $name->pluralModelLabel(),
        'navigationLabel' => $name->navigationLabel(),
    ])->toBe($case);
})->with(vectorCases('names', 'cases', 'name'));

it('derives a key from a label', function (array $case) {
    /** @var array{label: string, key: string} $case */
    expect((new Name($case['label']))->id())->toBe($case['key']);
})->with(vectorCases('names', 'labels', 'label'));

it('names an ability', function (array $case) {
    /** @var array{go: array{owner: string, method: string}, name: ?string, reason?: string} $case */
    $of = fn (): string => AbilityName::of($case['go']['owner'], $case['go']['method']);

    if ($case['name'] === null) {
        expect($of)->toThrow(InvalidArgumentException::class, $case['reason'] ?? '');
    } else {
        expect($of())->toBe($case['name']);
    }
})->with(vectorCases('ability-names', 'cases', 'go'));

it('stores a name in 255 characters', function (array $case) {
    /** @var array{name: string, stored: string} $case */
    expect(StoredName::of($case['name']))->toBe($case['stored']);
})->with(vectorCases('stored-names', 'names', 'name'));

it('hashes the parts of a key', function (array $case) {
    /** @var array{name: string, parts: list<string>, key: string} $case */
    expect(StoredName::key($case['name'], ...$case['parts']))->toBe($case['key']);
})->with(vectorCases('stored-names', 'keys', 'name'));

it('stores what the activity log keeps beside a write under the vectors\' names', function () {
    /** @var array{events: list<string>} $vectors */
    $vectors = vectors('stored-names');
    $own = array_column(array_filter(LoggedEvent::cases(), fn (LoggedEvent $event): bool => $event->kind() === ActivityKind::Security), 'value');

    expect($own)->toEqualCanonicalizing($vectors['events']);
});

it('averages a decimal column', function (array $case) {
    /** @var array{sum: string, count: int, average: string} $case */
    expect(DecimalAverage::of($case['sum'], $case['count']))->toBe($case['average']);
})->with(vectorCases('averages', 'cases', 'sum'));

it('says an amount in minor units with its currency', function (array $case) {
    /** @var array{currency: string, value: int|string, amount: string} $case */
    expect(Codes::amount((string) $case['value'], $case['currency']))->toBe("{$case['amount']} {$case['currency']}")
        ->and(Codes::inMinorUnits($case['amount'], $case['currency']))->toBe((string) $case['value']);
})->with(vectorCases('minor-amounts', 'cases', 'value'));

it('compares the periods of a range', function (array $case) {
    /** @var array{now: string, timezone: string, range: string} $case */
    [$range, $now] = [StatRange::of($case['range']), CarbonImmutable::parse($case['now'])->setTimezone($case['timezone'])];

    expect([
        'now' => $case['now'],
        'timezone' => $case['timezone'],
        'range' => $case['range'],
        'previous' => moments(...$range->previous($now)),
        'current' => moments(...$range->current($now)),
        'days' => $range->length($now),
    ])->toBe($case);
})->with(vectorCases('stat-ranges', 'cases', 'range'));

it('compares given days with as many before them', function (array $case) {
    /** @var array{now: string, timezone: string, from: string, to: string} $case */
    $days = StatDays::between(CarbonImmutable::parse($case['from']), CarbonImmutable::parse($case['to']), CarbonImmutable::parse($case['now'])->setTimezone($case['timezone']));

    expect([
        'now' => $case['now'],
        'timezone' => $case['timezone'],
        'from' => $case['from'],
        'to' => $case['to'],
        'previous' => moments(...$days->previous),
        'current' => moments(...$days->current),
        'days' => $days->length,
    ])->toBe($case);
})->with(vectorCases('stat-ranges', 'between', 'from'));

it('gives the days of a named range', function (array $case) {
    /** @var array{now: string, timezone: string, locale: string, range: string, from: ?string, until: ?string} $case */
    $days = DateRange::from($case['range'])->days(CarbonImmutable::parse($case['now'])->setTimezone($case['timezone']), Codes::weekStart($case['locale']));

    expect(array_map(fn (?DateTimeImmutable $day): ?string => $day?->format('Y-m-d'), $days))->toBe([$case['from'], $case['until']]);
})->with(vectorCases('date-ranges', 'cases', 'range'));

it('arranges a dashboard as the vectors do', function (array $case) {
    /** @var array{declared: list<string|array{name: string, hiddenByDefault?: bool}>, denied?: list<string>, stored: list<array<string, mixed>>, shown: list<string|array{name: string, columnSpan: int|string}>, hidden: list<string>} $case */
    $declared = declaredWidgets($case['declared']);
    $arranged = array_filter(Arrangement::of($declared, storedWidgets($case['stored'])), fn (PlacedWidget $widget): bool => ! in_array($widget->name, $case['denied'] ?? [], true));
    $shown = array_values(array_filter($arranged, fn (PlacedWidget $widget): bool => ! $widget->isHidden));
    $hidden = array_diff(array_column($declared, 'name'), array_column($shown, 'name'), $case['denied'] ?? []);

    expect(wire($shown))->toBe(array_map(fn (string|array $widget): array => is_string($widget) ? ['name' => $widget] : $widget, $case['shown']))
        ->and(array_values($hidden))->toBe($case['hidden']);
})->with(vectorCases('dashboard-layouts', 'arranged', 'case'));

it('keeps the layout that a page writes as the vectors do', function (array $case) {
    /** @var array{declared: list<string|array{name: string, hiddenByDefault?: bool}>, denied?: list<string>, stored: list<array<string, mixed>>, sent: array{widgets: list<array<string, mixed>>, hidden: list<string>}, kept: list<array<string, mixed>>} $case */
    $sent = [...storedWidgets($case['sent']['widgets']), ...array_map(fn (string $name): PlacedWidget => new PlacedWidget($name, isHidden: true), $case['sent']['hidden'])];
    $kept = Arrangement::kept(declaredWidgets($case['declared']), $case['denied'] ?? [], storedWidgets($case['stored']), $sent);

    expect(wire($kept))->toBe($case['kept']);
})->with(vectorCases('dashboard-layouts', 'written', 'case'));

it('names every range of days that the vectors list', function () {
    /** @var array{cases: list<array{range: string}>} $vectors */
    $vectors = vectors('date-ranges');

    expect(array_column(DateRange::cases(), 'value'))->toBe(array_values(array_unique(array_column($vectors['cases'], 'range'))));
});

it('refuses a range that the contract lacks', function (string $range) {
    StatRange::of($range);
})->with(['0d', '07d', '7', '7d ', "7d\n", 'week'])->throws(InvalidArgumentException::class);

it('evaluates an expression', function (array $case) {
    /** @var array{expr: mixed, values: array<string, mixed>, expected: bool, translatable?: list<string>, locale?: string} $case */
    $values = new FormValues($case['values'], $case['translatable'] ?? [], $case['locale'] ?? null);
    $condition = condition($case['expr']);
    assert($condition instanceof Expr);

    expect(Condition::holds($condition, $values))->toBe($case['expected']);
})->with(vectorCases('expr-cases', 'cases', 'name'));

it("settles the fields' conditions", function (array $case) {
    /** @var array{fields: list<array<string, mixed>>, values: array<string, mixed>, excluded?: list<string>, required?: list<string>, unsettled?: list<string>} $case */
    $fields = [];
    foreach ($case['fields'] as $field) {
        assert(is_string($field['name']));
        $fields[] = new FieldBase(
            label: '',
            name: $field['name'],
            required: false,
            visibleWhen: condition($field['visibleWhen'] ?? null),
            hiddenWhen: condition($field['hiddenWhen'] ?? null),
            requiredWhen: condition($field['requiredWhen'] ?? null),
            disabledWhen: condition($field['disabledWhen'] ?? null),
        );
    }
    $around = Arr::mapWithKeys($case['values'], fn (mixed $value, string $name): array => str_starts_with($name, '../') ? [substr($name, 3) => $value] : []);
    $states = FieldStates::resolve($fields, new FormValues($case['values'], around: new FormValues($around)));

    expect($states->unsettled)->toBe($case['unsettled'] ?? []);
    if (! isset($case['unsettled'])) {
        expect($states->excluded)->toBe($case['excluded'] ?? null)->and($states->required)->toBe($case['required'] ?? null);
    }
})->with(vectorCases('field-state-cases', 'cases', 'name'));

it('reads a hidden field that submits its value all the same', function () {
    $never = condition(['op' => 'or', 'exprs' => []]);
    $fields = [
        new FieldBase('Slug', 'slug', false, dehydratedWhenHidden: true, visibleWhen: $never),
        new FieldBase('Note', 'note', false, requiredWhen: condition(['op' => 'filled', 'field' => 'slug'])),
    ];
    $states = FieldStates::resolve($fields, new FormValues(['slug' => 'hello']));

    expect($states->excluded)->toBe([])->and($states->required)->toBe(['note']);
});

it('finds icons', function (array $case) {
    /** @var array{search: string, finds: list<string>} $case */
    /** @var list<string> $icons */
    $icons = vectors('icon-search')['icons'];

    expect(IconSearch::find($icons, $case['search']))->toBe($case['finds']);
})->with(vectorCases('icon-search', 'cases', 'description'));

it('checks an icon set', function (array $case) {
    /** @var array{id: string, drawings: array<mixed>, icons: array<string, string>, problems: list<string>, covers: bool} $case */
    $set = new IconSet($case['id'], $case['drawings'], $case['icons']);

    expect($set->problems())->toBe($case['problems'])->and($set->covers())->toBe($case['covers']);
})->with(vectorCases('icon-sets', 'cases', 'description'));

it('draws with the elements and the attributes of the contract', function () {
    /** @var array{prefixItems: array{array{enum: list<string>}, array{propertyNames: array{enum: list<string>}}}} $element */
    $element = Definitions::at('IconElement');

    expect(IconSet::ELEMENTS)->toBe($element['prefixItems'][0]['enum'])
        ->and(IconSet::ATTRIBUTES)->toBe($element['prefixItems'][1]['propertyNames']['enum']);
});

it("words Laravel's rules as Laravel does", function (array $case) {
    /** @var array{rule: string, kind?: string, key: string} $case */
    /** @var array<string, string> $catalog */
    $catalog = json_decode((string) file_get_contents(Contract::root().'/packages/core/lang/en.json'), true, flags: JSON_THROW_ON_ERROR);
    $message = $case['rule'].(isset($case['kind']) ? ".{$case['kind']}" : '');
    $laravel = require dirname(__DIR__).'/vendor/laravel/framework/src/Illuminate/Translation/lang/en/validation.php';
    assert(is_array($laravel));

    expect($case['key'])->toBe("validation.{$message}")->and($catalog[$case['key']])->toBe(data_get($laravel, $message));
})->with(vectorCases('validation-messages', 'rules', 'key'));

it('counts the spellings of a login as one', function (array $case) {
    /** @var array{login: string, spellings: list<string>} $case */
    expect(array_unique(array_map(AccountThrottle::login(...), $case['spellings'])))->toBe([AccountThrottle::login($case['login'])]);
})->with(vectorCases('login-keys', 'same', 'login'));

it('reads the browser, the system and the kind of a device', function (array $case) {
    /** @var array{userAgent: string, device: array<string, string>} $case */
    $read = UserAgent::read($case['userAgent']);

    expect(array_filter(['browser' => $read->browser, 'system' => $read->system, 'kind' => $read->kind?->value]))->toBe($case['device']);
})->with(vectorCases('user-agents', 'cases', 'name'));

it('reads a user agent by the rules', function () {
    /** @var array{browsers: list<array{name: string, tokens: list<string>}>, systems: list<array{name: string, kind: string, tokens: list<string>}>} $rules */
    $rules = vectors('user-agents')['rules'];

    expect(UserAgent::BROWSERS)->toBe(array_column($rules['browsers'], 'tokens', 'name'))
        ->and(array_map(fn (array $system): array => [$system[0]->value, $system[1]], UserAgent::SYSTEMS))
        ->toBe(array_combine(array_column($rules['systems'], 'name'), array_map(fn (array $rule): array => [$rule['kind'], $rule['tokens']], $rules['systems'])));
});

it('counts the logins of any script apart', function () {
    /** @var list<string> $apart */
    $apart = vectors('login-keys')['apart'];
    $keys = array_map(AccountThrottle::login(...), ['', ...$apart]);

    expect(array_unique($keys))->toHaveCount(count($apart) + 1);
});

it('embeds the codes that every language offers', function () {
    expect(file_get_contents(dirname(__DIR__).'/resources/codes.json'))->toBe(file_get_contents(Contract::root().'/conformance/vectors/codes.json'));
});

it('writes a phone number in E.164, or refuses it', function (array $case) {
    /** @var array{text: string, defaultCountry?: string, only?: list<string>, value: string, error?: string} $case */
    $phones = new PhoneNumbers($case['defaultCountry'] ?? null, $case['only'] ?? []);

    expect($phones->normalize($case['text']))->toBe($case['value'])->and($phones->refusal($case['text']))->toBe($case['error'] ?? null);
})->with(vectorCases('phone-numbers', 'cases', 'name'));

it('fills the merge tags of plain text, and names the first that it doesn\'t know', function (array $case) {
    /** @var array{text: string, filled: string, unknown?: string} $case */
    /** @var array<string, string> $values */
    $values = vectors('merge-tags')['values'];

    expect(MergeTags::fill($case['text'], fn (string $tag): ?string => $values[$tag] ?? null))->toBe($case['filled'])
        ->and(MergeTags::firstUnknown($case['text'], array_keys($values)))->toBe($case['unknown'] ?? null);
})->with(vectorCases('merge-tags', 'cases', 'text'));

it('tells a file by its first bytes', function (array $case) {
    /** @var array{bytes: string, type: string|null, viewer: string|null} $case */
    $type = FileType::of((string) hex2bin($case['bytes']));

    expect([$type?->mimeType, $type?->viewer->value])->toBe([$case['type'], $case['viewer']]);
})->with(vectorCases('file-types', 'cases', 'name'));

it('ends a link to a file on a multiple of five minutes', function (array $case) {
    /** @var array{now: string, expiresAt: string} $case */
    $end = CarbonImmutable::withTestNow($case['now'], FileLinks::end(...));

    expect($end->toIso8601ZuluString())->toBe($case['expiresAt']);
})->with(vectorCases('file-links', 'cases', 'now'));

it("draws the brand's initials for a tab without an icon of its own", function (array $case) {
    /** @var array{brandName: string, svg: string} $case */
    expect(BrandIcon::url($case['brandName']))->toBe('data:image/svg+xml;base64,'.base64_encode($case['svg']));
})->with(vectorCases('brand-icons', 'cases', 'brandName'));
