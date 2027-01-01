<?php

declare(strict_types=1);

use Halogen\Declarations;
use Halogen\Eloquent\Columns;
use Halogen\Form\CustomField;
use Halogen\Form\DatePicker;
use Halogen\Form\DateRangePicker;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Field;
use Halogen\Form\Form;
use Halogen\Form\RelativeDate;
use Halogen\Form\RichEditor;
use Halogen\Form\RuleKind;
use Halogen\Form\Select;
use Halogen\Form\Slot;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Http\RecordForm;
use Halogen\InvalidDeclarations;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Tests\CommunityTestCase;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Fixtures\Models\Booking;
use Halogen\Tests\Parity\Corpus;
use Illuminate\Validation\Rule;
use Illuminate\Validation\ValidationException;

use function Pest\Laravel\travelTo;

uses(CommunityTestCase::class);

$booking = new Columns(Booking::class);

/**
 * @param  list<Field>  $fields
 * @return Halogen\Resource<Booking>
 */
function bookings(array $fields): Resource
{
    return new /** @extends Halogen\Resource<Booking> */ class($fields) extends Resource
    {
        protected string $model = Booking::class;

        /** @param list<Field> $fields */
        public function __construct(private array $fields) {}

        public function form(Columns $booking): Form
        {
            return Form::make($this->fields);
        }

        public function table(Columns $booking): Table
        {
            return Table::make([]);
        }
    };
}

/**
 * @param  list<Field>  $fields
 * @param  array<string, mixed>  $sent
 * @return array<string, list<string>>
 */
function errorsOf(array $fields, array $sent): array
{
    app()->instance(PanelDefinition::class, app(Panels::class)->get('community'));
    try {
        app(RecordForm::class)->validate($sent, bookings($fields), null);
    } catch (ValidationException $invalid) {
        /** @var array<string, list<string>> */
        return $invalid->errors();
    }

    return [];
}

it('checks a text', function (Closure $rule, string $valid, string $invalid, string $message) use ($booking) {
    $field = $rule(TextInput::make($booking->title));
    assert($field instanceof Field);
    $fields = [$field];

    expect(errorsOf($fields, ['title' => $valid]))->toBe([])
        ->and(errorsOf($fields, ['title' => $invalid]))->toBe(['title' => [$message]])
        ->and(errorsOf($fields, ['title' => '']))->toBe([]);
})->with([
    [fn (TextInput $field) => $field->length(3), 'abc', 'abcd', 'The title field must not be greater than 3 characters.'],
    [fn (TextInput $field) => $field->alpha(), 'Đà', 'Đà 1', 'The title field must only contain letters.'],
    [fn (TextInput $field) => $field->alphaDash(), 'a_b-1', 'a b', 'The title field must only contain letters, numbers, dashes, and underscores.'],
    [fn (TextInput $field) => $field->notRegex('^/admin'), '/blog', '/admin/x', 'The title field format is invalid.'],
    [fn (TextInput $field) => $field->ascii(), 'abc', 'é', 'The title field must only contain single-byte alphanumeric characters and symbols.'],
    [fn (TextInput $field) => $field->uuid(), '7c9e6679-7425-40de-944b-e07fc1f90ae7', '7c9e', 'The title field must be a valid UUID.'],
    [fn (TextInput $field) => $field->ulid(), '01ARZ3NDEKTSV4RRFFQ69G5FAV', '01ARZ', 'The title field must be a valid ULID.'],
    [fn (TextInput $field) => $field->ip(), '::1', '1.2.3', 'The title field must be a valid IP address.'],
    [fn (TextInput $field) => $field->ipv4(), '1.2.3.4', '::1', 'The title field must be a valid IPv4 address.'],
    [fn (TextInput $field) => $field->ipv6(), '::1', '1.2.3.4', 'The title field must be a valid IPv6 address.'],
    [fn (TextInput $field) => $field->macAddress(), '00:1A:2B:3C:4D:5E', '00:1A', 'The title field must be a valid MAC address.'],
    [fn (TextInput $field) => $field->json(), '{"a": 1}', '{a}', 'The title field must be a valid JSON string.'],
    [fn (TextInput $field) => $field->mergeTags(['first_name' => 'First name']), 'Hi {{first_name}}', '{{ first_name }}, {{old}}', 'The title field doesn\'t take the merge tag {{ old }}.'],
    [fn (TextInput $field) => $field->hexColor(), '#fa0', '#fa', 'The title field must be a valid hexadecimal color.'],
    [fn (TextInput $field) => $field->endsWith('.md', 'a,b'), 'xa,b', 'x.txt', 'The title field must end with one of the following: .md, a,b.'],
    [fn (TextInput $field) => $field->doesntStartWith('/'), 'a/', '/a', 'The title field must not start with one of the following: /.'],
    [fn (TextInput $field) => $field->doesntEndWith('/'), '/a', 'a/', 'The title field must not end with one of the following: /.'],
    [fn (TextInput $field) => $field->oneOf('a,b', 'c'), 'a,b', 'a', 'The selected title is invalid.'],
    [fn (TextInput $field) => $field->rules(['lowercase']), 'abc', 'Abc', 'The title field must be lowercase.'],
    [fn (TextInput $field) => $field->rules(['ascii', Rule::notIn(['admin'])])->rules([['starts_with', 'a']]), 'abc', 'admin', 'The selected title is invalid.'],
    [fn (TextInput $field) => $field->maxLength(2)->validationMessage(RuleKind::Max, 'Shorten the :attribute.'), 'ab', 'abc', 'Shorten the title.'],
]);

it('checks a field beside another', function (Closure $rule, mixed $value, mixed $other, ?string $message) use ($booking) {
    $field = $rule(TextInput::make($booking->title));
    assert($field instanceof Field);
    $fields = [$field, TextInput::make($booking->code)->nullable(), Toggle::make($booking->paid)];

    expect(errorsOf($fields, ['title' => $value, 'code' => $other]))->toBe($message === null ? [] : ['title' => [$message]]);
})->with([
    [fn (TextInput $field) => $field->prohibited(), 'a', null, 'The title field is prohibited.'],
    [fn (TextInput $field) => $field->prohibited(), ' ', null, null],
    [fn (TextInput $field) => $field->prohibitedIf($booking->code, 'x'), 'a', 'x', 'The title field is prohibited when code is x.'],
    [fn (TextInput $field) => $field->prohibitedIf($booking->code, 'x'), 'a', 'y', null],
    [fn (TextInput $field) => $field->prohibitedUnless($booking->paid, false), 'a', 'y', null],
    [fn (TextInput $field) => $field->prohibits($booking->code), 'a', 'y', 'The title field prohibits code from being present.'],
    [fn (TextInput $field) => $field->prohibits($booking->code), 'a', '', null],
    [fn (TextInput $field) => $field->same($booking->code), 'a', 'b', 'The title field must match code.'],
    [fn (TextInput $field) => $field->same($booking->code), 'a', 'a', null],
    [fn (TextInput $field) => $field->different($booking->code), 'a', 'a', 'The title field and code must be different.'],
    [fn (TextInput $field) => $field->different($booking->code), 'a', null, null],
    [fn (TextInput $field) => $field->requiredUnless($booking->code, 'x'), '', 'y', 'The title field is required.'],
    [fn (TextInput $field) => $field->requiredUnless($booking->code, 'x'), '', 'x', null],
    [fn (TextInput $field) => $field->requiredWithout($booking->code), '', '', 'The title field is required.'],
    [fn (TextInput $field) => $field->requiredIfAccepted($booking->paid)->requiredWith($booking->code), '', 'x', 'The title field is required.'],
]);

it('compares two fields as every language does', function (string $rule, array $field, array $other, bool $passes) use ($booking) {
    /** @var array{kind: string, value?: mixed} $field */
    /** @var array{kind: string, value?: mixed} $other */
    [$own, $beside] = array_map(
        fn (string $name, array $compared): TextInput => $compared['kind'] === 'text' ? TextInput::make($booking->input($name)) : TextInput::make($booking->input($name))->numeric(),
        ['field', 'other'],
        [$field, $other],
    );
    $own = $rule === 'same' ? $own->same($booking->input('other')) : $own->different($booking->input('other'));
    $sent = array_map(fn (array $compared): mixed => $compared['value'], array_filter(['field' => $field, 'other' => $other], fn (array $compared): bool => isset($compared['value'])));
    $refusal = $rule === 'same' ? 'The field field must match other.' : 'The field field and other must be different.';

    expect(errorsOf([$own, $beside], $sent))->toBe($passes ? [] : ['field' => [$refusal]]);
})->with(function (): iterable {
    /** @var array{cases: list<array{name: string, rule: string, field: array<string, mixed>, other: array<string, mixed>, passes: bool}>} $vectors */
    $vectors = json_decode((string) file_get_contents(Contract::root().'/conformance/vectors/rule-cases.json'), true, flags: JSON_THROW_ON_ERROR);
    foreach ($vectors['cases'] as ['name' => $name, 'rule' => $rule, 'field' => $field, 'other' => $other, 'passes' => $passes]) {
        yield "{$rule}: {$name}" => [$rule, $field, $other, $passes];
    }
});

it('compares two numbers', function (string $rule, int $other, ?string $message) use ($booking) {
    $fields = [
        match ($rule) {
            'gt' => TextInput::make($booking->reserved)->gt($booking->capacity),
            'gte' => TextInput::make($booking->reserved)->gte($booking->capacity),
            default => TextInput::make($booking->reserved)->lt($booking->capacity),
        },
        TextInput::make($booking->capacity),
    ];

    // Text would order 9 after 10.
    expect(errorsOf($fields, ['reserved' => '9', 'capacity' => $other]))->toBe($message === null ? [] : ['reserved' => [$message]])
        ->and(errorsOf($fields, ['reserved' => '9']))->toBe([]);
})->with([
    ['gt', 9, 'The reserved field must be greater than 9.'],
    ['gt', 8, null],
    ['gte', 10, 'The reserved field must be greater than or equal to 10.'],
    ['gte', 9, null],
    ['lt', 9, 'The reserved field must be less than 9.'],
    ['lt', 10, null],
]);

it('takes the currency of an amount from another field', function () use ($booking) {
    $amount = fn (): TextInput => TextInput::make($booking->reserved)->money('USD')->moneyFrom($booking->code)->minorUnits();
    $fields = [TextInput::make($booking->code), $amount()->minValue(0)];

    expect(errorsOf($fields, ['code' => 'JPY', 'reserved' => -1]))->toBe(['reserved' => ['The reserved field must be at least 0.']])
        ->and($fields[1]->toSchema()->currencyFrom)->toBe('code')
        ->and($fields[1]->valueDescription())->toBe('An amount in the smallest unit of the currency in `code`: 1999 is 19.99 USD.')
        ->and($fields[1]->problems())->toBe([])
        ->and($amount()->minValue(1000)->problems())->toBe(['bounds an amount in minor units whose currency another field holds, and 1000 is 10.00 in US dollars and 1,000 in yen. Keep a bound of zero alone, and check any other in a rule.']);
});

it('says the bounds of an amount in minor units as amounts', function (int|float $reserved, int $capacity, array $messages) use ($booking) {
    $fields = [
        TextInput::make($booking->reserved)->minorUnits()->money('USD')->minValue(1000)->maxValue(500000)->multipleOf(5)->gt($booking->capacity)
            ->validationMessage(RuleKind::Max, 'At most :max.'),
        TextInput::make($booking->capacity),
    ];

    expect(errorsOf($fields, ['reserved' => $reserved, 'capacity' => $capacity]))->toBe($messages === [] ? [] : ['reserved' => $messages])
        ->and($fields[0]->toSchema()->minorUnits)->toBeTrue()
        ->and($fields[0]->valueDescription())->toBe('An amount in the smallest unit of USD: 1999 is 19.99 USD.')
        ->and(TextInput::make($booking->reserved)->minorUnits()->problems())->toBe(['has minorUnits() without a currency, whose digits the amount needs: call `money()` too.']);
})->with([
    [2000, 5, []],
    [1999, 5, ['The reserved field must be a multiple of 0.05 USD.']],
    [995, 5, ['The reserved field must be at least 10.00 USD.']],
    [1995, 1999, ['The reserved field must be greater than 19.99 USD.']],
    [500005, 5, ['At most 5000.00 USD.']],
    [1000.5, 5, ['The reserved field must be an integer.']],
]);

it('compares a date with another, with today and with now', function (Closure $rule, string $value, ?string $message) use ($booking) {
    travelTo('2026-03-10 23:00:00');
    $field = $rule(DateTimePicker::make($booking->starts_at));
    assert($field instanceof Field);
    $fields = [$field, DateTimePicker::make($booking->closes_at)];

    expect(errorsOf($fields, ['starts_at' => $value, 'closes_at' => '2026-03-20T00:00:00Z']))->toBe($message === null ? [] : ['starts_at' => [$message]]);
})->with([
    [fn (DateTimePicker $field) => $field->after($booking->closes_at), '2026-03-20T00:00:00Z', 'The starts at field must be a date after closes at.'],
    [fn (DateTimePicker $field) => $field->after($booking->closes_at), '2026-03-20T00:00:01Z', null],
    [fn (DateTimePicker $field) => $field->afterOrEqual($booking->closes_at), '2026-03-19T23:59:59Z', 'The starts at field must be a date after or equal to closes at.'],
    [fn (DateTimePicker $field) => $field->before($booking->closes_at), '2026-03-20T00:00:00Z', 'The starts at field must be a date before closes at.'],
    // It is the 11th already in Tokyo, and in UTC.
    [fn (DateTimePicker $field) => $field->afterDate(RelativeDate::Today), '2026-03-11T04:00:00Z', null],
    [fn (DateTimePicker $field) => $field->afterDate(RelativeDate::Today)->timezone('Asia/Tokyo'), '2026-03-11T14:59:59Z', 'The starts at field must be a date after today.'],
    [fn (DateTimePicker $field) => $field->beforeDate(RelativeDate::Today), '2026-03-11T03:30:00Z', 'The starts at field must be a date before today.'],
    [fn (DateTimePicker $field) => $field->beforeDate(RelativeDate::Now), '2026-03-11T03:00:01Z', 'The starts at field must be a date before now.'],
    [fn (DateTimePicker $field) => $field->beforeDate(RelativeDate::Now), '2026-03-11T02:59:59Z', null],
    [fn (DateTimePicker $field) => $field->withoutTimezone()->afterDate(RelativeDate::Now), '2026-03-10T23:00:01', null],
    [fn (DateTimePicker $field) => $field->withoutTimezone()->afterDate(RelativeDate::Now), '2026-03-10T22:59:59', 'The starts at field must be a date after now.'],
    [fn (DateTimePicker $field) => $field->withoutTime()->afterDate(RelativeDate::Now), '2026-03-10', 'The starts at field must be a date after now.'],
    [fn (DateTimePicker $field) => $field->withoutTime()->beforeDate(RelativeDate::Now), '2026-03-10', null],
]);

it('compares the days of dates that have a time behind them', function (Closure $rule, string $value, bool $passes) use ($booking) {
    $field = $rule(DatePicker::make($booking->starts_at));
    assert($field instanceof Field);

    expect(errorsOf([$field, DatePicker::make($booking->closes_at)], ['starts_at' => $value, 'closes_at' => '2026-03-20T16:05:00Z']) === [])->toBe($passes);
})->with([
    [fn (DateTimePicker $field) => $field->afterOrEqual($booking->closes_at), '2026-03-20', true],
    [fn (DateTimePicker $field) => $field->after($booking->closes_at), '2026-03-20T18:00:00Z', false],
    [fn (DateTimePicker $field) => $field->before($booking->closes_at), '2026-03-20', false],
    [fn (DateTimePicker $field) => $field->before($booking->closes_at), '2026-03-19', true],
    [fn (DateTimePicker $field) => $field->same($booking->closes_at), '2026-03-20', true],
    [fn (DateTimePicker $field) => $field->different($booking->closes_at), '2026-03-20', false],
    [fn (DateTimePicker $field) => $field->different($booking->closes_at), '2026-03-21', true],
]);

it('takes a range that ends on the day it starts, whatever the time behind either', function () use ($booking) {
    $fields = DateRangePicker::make($booking->starts_at, $booking->closes_at)->withoutTime()->fields();

    expect(errorsOf($fields, ['starts_at' => '2026-03-20T16:05:00Z', 'closes_at' => '2026-03-20']))->toBe([])
        ->and(errorsOf($fields, ['starts_at' => '2026-03-20T16:05:00Z', 'closes_at' => '2026-03-19']))->toHaveKey('closes_at');
});

it('names the field for a member of its value', function (array $place) use ($booking) {
    $field = CustomField::make($booking->tags, 'MapPicker')->rules([
        'required_array_keys:lat,lng',
        fn (string $attribute, mixed $value, Closure $fail) => is_array($value) && in_array(null, $value, true) ? $fail('A coordinate is missing.') : null,
    ]);

    expect(array_keys(errorsOf([$field], ['tags' => $place])))->toBe(['tags']);
})->with([
    'missing' => [['lat' => 21.0245]],
    'null' => [['lat' => null, 'lng' => 105.8532]],
]);

it('limits the text of a rich editor, and not its markup', function () use ($booking) {
    $text = RichEditor::make($booking->title)->minLength(3)->maxLength(5);
    expect(errorsOf([$text], ['title' => '<p><strong>Hello</strong></p>']))->toBe([])
        ->and(errorsOf([$text], ['title' => '<p></p>']))->toBe([])
        ->and(errorsOf([$text], ['title' => '<p>Hi</p>']))->toBe(['title' => ['The title field must be at least 3 characters.']])
        ->and(errorsOf([$text->validationMessage(RuleKind::Max, 'Keep it under :max.')], ['title' => '<p>Hello!</p>']))->toBe(['title' => ['Keep it under 5.']])
        ->and($text->valueDescription())->toBe('Between 3 and 5 characters of text, without the markup.');

    $document = RichEditor::make($booking->tags)->maxLength(5);
    $of = fn (string $text): array => ['tags' => ['type' => 'doc', 'content' => [['type' => 'paragraph', 'content' => [['type' => 'text', 'text' => $text]]]]]];
    expect(errorsOf([$document], $of('Hello')))->toBe([])
        ->and(errorsOf([$document], $of('Hello!')))->toBe(['tags' => ['The tags field must not be greater than 5 characters.']]);
});

it('gives the browser every pattern, and Laravel each with its own message', function () use ($booking) {
    $schema = TextInput::make($booking->title)->alphaNum()->regex('^[a-z]')->toSchema();

    expect($schema->pattern)->toBe('(?=(?:^[\p{L}\p{M}\p{N}]+$)$)(?=(?:^[a-z])$).*')
        ->and(TextInput::make($booking->title)->regex('^a~b$')->toSchema()->pattern)->toBe('^a~b$')
        ->and(errorsOf([TextInput::make($booking->title)->regex('^a~b$')], ['title' => 'a~b']))->toBe([]);
});

it('reports the rules that a field can\'t have', function () use ($booking) {
    $bookings = bookings([
        TextInput::make($booking->title)->regex('/^a$/')->notRegex('(')->lte($booking->reserved),
        TextInput::make($booking->capacity)->alpha()->startsWith('1')->gt($booking->reserved),
        TextInput::make($booking->code)->liveOnBlur()->afterLabel(Slot::characterCount())->editableFor('publish'),
        TextInput::make($booking->status)->currentPassword(),
        TextInput::make($booking->pin)->password()->confirmed(),
        TextInput::make($booking->input('seat'))->unique(),
        Textarea::make($booking->remarks)->regex('[')->hintIcon(Icon::Info)->hintIconTooltip('Fine'),
        TextInput::make($booking->handle)->existsIn((new Columns(Booking::class))->code),
    ]);
    $problems = [];
    try {
        app(Declarations::class)->check([$bookings]);
    } catch (InvalidDeclarations $invalid) {
        $problems = $invalid->problems;
    }

    expect(array_map(fn (string $problem): string => substr($problem, (int) strpos($problem, 'form(): ') + 8), $problems))->toBe([
        'TextInput [title] has the pattern [/^a$/], which PHP can\'t read. Write it without delimiters.',
        'TextInput [title] has the pattern [(], which PHP can\'t read. Write it without delimiters.',
        'TextInput [title] compares numbers with lte(), and isn\'t one: make it `numeric()`.',
        'TextInput [title] has a rule that reads [reserved], and the form has no field of it. Add the field.',
        'TextInput [capacity] is a number, which alpha() and startsWith() can\'t read.',
        'TextInput [capacity] has a rule that reads [reserved], and the form has no field of it. Add the field.',
        'TextInput [code] counts its characters after its label: do it under the input, with `belowContent()`.',
        'TextInput [code] waits to send its state, and has no `afterStateUpdated()` that reads it.',
        'TextInput [code] asks for the ability [publish], which Halogen\\Tests\\Fixtures\\Policies\\BookingPolicy lacks. Add the method.',
        'TextInput [status] takes the current password without masking it: call `password()` too.',
        'TextInput [pin] has a rule that reads [pin_confirmation], and the form has no field of it. Add the field.',
        'TextInput [seat] is a value that no record holds, so no other can have it: name a column with `uniqueIn()`.',
        'Textarea [remarks] has the pattern [[], which PHP can\'t read. Write it without delimiters.',
    ]);
});

it('starts a choice of yes or no with either', function () use ($booking) {
    $field = Select::boolean($booking->paid)->default(false);

    expect($field->problems())->toBe([])
        ->and(Corpus::decode($field->toSchema()))->toHaveKey('default', false);
});
