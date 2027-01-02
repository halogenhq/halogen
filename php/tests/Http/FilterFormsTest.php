<?php

declare(strict_types=1);

use Halogen\Authorization\PanelAbilities;
use Halogen\Authorization\PanelAbility;
use Halogen\Eloquent\Columns;
use Halogen\Form\CustomField;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTables;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\Schema\DateRange;
use Halogen\Schema\Operation;
use Halogen\Table\BooleanConstraint;
use Halogen\Table\ChosenPeriod;
use Halogen\Table\CustomFilter;
use Halogen\Table\DateConstraint;
use Halogen\Table\DateFilter;
use Halogen\Table\Filter;
use Halogen\Table\FormFilter;
use Halogen\Table\Indicator;
use Halogen\Table\NumberConstraint;
use Halogen\Table\QueryBuilder;
use Halogen\Table\RelationshipConstraint;
use Halogen\Table\SelectConstraint;
use Halogen\Table\Sort;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextConstraint;
use Halogen\Tests\Fixtures\Workshop\Booked;
use Halogen\Tests\Fixtures\Workshop\MechanicResource;
use Halogen\Tests\Fixtures\Workshop\Near;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Tests\Fixtures\Workshop\RepairResource;
use Halogen\Tests\Fixtures\Workshop\Spent;
use Halogen\Tests\Fixtures\Workshop\Stage;
use Halogen\Tests\WorkshopTestCase;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Http\Request;
use Illuminate\Testing\TestResponse;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\getJson;
use function Pest\Laravel\travelTo;

uses(WorkshopTestCase::class);

beforeEach(fn () => actingAs(user('editor')));

/** @param Closure(Columns<Repair>): list<Filter> $filters */
function filtered(Closure $filters): void
{
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title), TextColumn::make($repair->code)->visibleFor('seeCode')])->defaultSort($repair->id)->filters($filters($repair)));
}

/** @return list<string> */
function titlesOf(string $query): array
{
    /** @var list<string> */
    return data_get(bench($query), 'records.data.*.title');
}

/** @param array<mixed> $rules */
function ruled(array $rules): string
{
    return http_build_query(['filter' => ['builder' => $rules]]);
}

/**
 * @param  string|list<string>|null  $value
 * @return array{constraint: string, operator: string, value?: string|list<string>}
 */
function oneRule(string $constraint, string $operator, string|array|null $value = null): array
{
    return ['constraint' => $constraint, 'operator' => $operator, ...($value === null ? [] : ['value' => $value])];
}

it('filters by the values of a form that its fields take', function () {
    filtered(fn (Columns $repair): array => [
        FormFilter::make('spent', Spent::class, fn (Columns $input): array => [
            TextInput::make($input->min)->integer()->minValue(1), TextInput::make($input->max)->integer(), TextInput::make($input->code)->visibleFor('seeCode'),
        ])
            ->queryUsing(function (Builder $query, Spent $spent): void {
                $query->when($spent->min !== null, fn (Builder $query) => $query->where('minutes', '>=', $spent->min))
                    ->when($spent->max !== null, fn (Builder $query) => $query->where('minutes', '<=', $spent->max))
                    // What the closure adds stays in parentheses.
                    ->when($spent->code !== null, fn (Builder $query) => $query->orWhere('code', $spent->code));
            })
            ->indicatorsUsing(fn (Spent $spent, Columns $input): array => $spent->min === null ? [] : [Indicator::make("{$spent->min} min or more")->removing($input->min)]),
    ]);
    foreach ([5, 20, 40] as $minutes) {
        repair(['title' => "Took {$minutes}", 'minutes' => $minutes, 'code' => 'K-9']);
    }

    expect(titlesOf('filter[spent][min]=10&filter[spent][max]=30'))->toBe(['Took 20'])
        ->and(bench('filter[spent][min]=10')['filterIndicators'])->toEqual(['spent' => [['label' => '10 min or more', 'field' => 'min', 'removable' => true]]])
        ->and(data_get(bench('filter[spent][min]=10&filter[spent][other]=1'), 'query.filters'))->toBe(['spent' => ['min' => '10']])
        ->and(titlesOf('filter[spent][min]=0&filter[spent][max]=30'))->toHaveCount(3)
        ->and(titlesOf('filter[spent][min]=ten'))->toHaveCount(3)
        ->and(titlesOf('filter[spent]=10'))->toHaveCount(3)
        ->and(bench('filter[spent][min]=0'))->toMatchArray(['filterIndicators' => []])
        // The field that the user may not see takes nothing.
        ->and(titlesOf('filter[spent][min]=30&filter[spent][code]=K-9'))->toBe(['Took 40'])
        ->and(bench('filter[spent][code]=K-9')['filterForms'])->toBe([])
        ->and(data_get(bench(), 'resource.table.filters.0.form.components.*.name'))->toBe(['min', 'max']);
});

it("lists the abilities of a filter's fields among those that the panel checks", function () {
    filtered(fn (Columns $repair): array => [
        FormFilter::make('spent', Spent::class, fn (Columns $input): array => [TextInput::make($input->code)->visibleFor('lookOnly')])->queryUsing(fn (Builder $query, Spent $spent) => $query),
    ]);
    app()->instance(PanelDefinition::class, app(Panels::class)->get('workshop'));

    expect(array_map(fn (PanelAbility $one): string => $one->ability->name, app(PanelAbilities::class)->all()))->toContain('RepairPolicy::look_only');
});

it('takes nothing for a field that the user may see but not set', function () {
    $asked = [];
    filtered(function (Columns $repair) use (&$asked): array {
        return [FormFilter::make('spent', Spent::class, fn (Columns $input): array => [
            TextInput::make($input->min)->integer(), TextInput::make($input->code)->editableFor('seeCode'),
        ])->queryUsing(function (Builder $query, Spent $spent) use (&$asked): void {
            $asked[] = [$spent->min, $spent->code];
        })];
    });
    repair(['title' => 'Kept', 'code' => 'K-9']);

    expect(titlesOf('filter[spent][code]=X-1'))->toBe(['Kept'])
        ->and($asked)->toBe([])
        ->and(bench('filter[spent][code]=X-1')['filterForms'])->toBe([])
        ->and(bench('filter[spent][min]=5&filter[spent][code]=X-1')['filterForms'])->toBe(['spent' => ['optionLabels' => [], 'values' => ['min' => 5]]])
        ->and(array_unique($asked, SORT_REGULAR))->toBe([[5, null]]);
});

/** @param Closure(Select): Select $select */
function booked(Closure $select): void
{
    filtered(fn (Columns $repair): array => [FormFilter::make('booked', Booked::class, fn (Columns $input): array => [
        $select(Select::relationship($repair->mechanic->name)),
        TextInput::make($input->minutes)->integer(),
        Select::make($input->code)->searchResultsUsing(fn (string $search): array => ['K-9' => $search])->optionLabelsUsing(fn (array $codes): array => array_combine($codes, $codes))->visibleFor('seeCode'),
    ])->queryUsing(fn (Builder $query, Booked $booked) => $query->where('mechanic_id', $booked->mechanic_id))]);
}

it('gives the form the values that its fields decode, and the title of the record that it chooses', function () {
    booked(fn (Select $select): Select => $select);
    $ada = mechanic('Ada');
    repair(['title' => 'Hers', 'mechanic_id' => $ada->id]);
    repair(['title' => 'Nobody']);

    expect(titlesOf("filter[booked][mechanic_id]={$ada->id}&filter[booked][minutes]=5"))->toBe(['Hers'])
        ->and(bench("filter[booked][mechanic_id]={$ada->id}&filter[booked][minutes]=5")['filterForms'])
        ->toBe(['booked' => ['optionLabels' => ['mechanic_id' => 'Ada'], 'values' => ['mechanic_id' => $ada->id, 'minutes' => 5]]])
        ->and(bench('filter[booked][mechanic_id]=999')['filterForms'])->toBe([])
        ->and(titlesOf('filter[booked][mechanic_id]=999'))->toHaveCount(2);
});

it("searches the records that a filter's form offers as the user types", function () {
    booked(fn (Select $select): Select => $select);
    $ada = mechanic('Ada');
    mechanic('Lin');
    $options = fn (string $path): TestResponse => getJson("/workshop/repairs/filters/{$path}");

    $options('booked/fields/mechanic_id/options?search=ad')->assertOk()->assertExactJson([['value' => (string) $ada->id, 'label' => 'Ada']]);
    $options('booked/fields/mechanic_id/options?page=1')->assertOk()->assertJsonPath('total', 2);
    $options('booked/fields/minutes/options')->assertNotFound();
    $options('booked/fields/nothing/options')->assertNotFound();
    $options('nothing/fields/mechanic_id/options')->assertNotFound();
    $options('booked/fields/code/options')->assertForbidden();
});

it("searches the select that a filter's form shows, of two on one column", function () {
    $searches = fn (Select $code, string $label): Select => $code->searchResultsUsing(fn (string $search): array => ['K-9' => $label])->optionLabelsUsing(fn (array $codes): array => ['K-9' => $label]);
    filtered(fn (Columns $repair): array => [FormFilter::make('booked', Booked::class, fn (Columns $input): array => [
        $searches(Select::make($input->code), 'Hidden')->hiddenOn(Operation::Create),
        $searches(Select::make($input->code), 'Shown')->hiddenOn(Operation::Edit),
    ])->queryUsing(fn (Builder $query, Booked $booked) => $query)]);

    getJson('/workshop/repairs/filters/booked/fields/code/options')->assertOk()->assertExactJson([['value' => 'K-9', 'label' => 'Shown']]);
});

it('refuses a select that opens a modal in the form of a filter', function () {
    booked(fn (Select $select): Select => $select->createOptionForm());

    expect(startProblems([new RepairResource, new MechanicResource]))->toContain(RepairResource::class.'::table(): FormFilter [booked]: Select [mechanic_id] opens a form or a table of its options, which a filter can\'t. Drop createOptionForm(), editOptionForm() and tableSelect().');
});

it('gives a component of the host the input that the query string writes', function () {
    filtered(fn (): array => [CustomFilter::make('near', 'VenueRadius', Near::class)->props(['zoom' => 11])
        ->queryUsing(fn (Builder $query, Near $near) => $query->where('minutes', '<=', (int) ($near->km * $near->place->lat))->when($near->stage !== null, fn (Builder $query) => $query->where('stage', $near->stage)))
        ->indicatorsUsing(fn (Near $near): array => [Indicator::make("Within {$near->km} km")->removable()])]);
    repair(['title' => 'Close', 'minutes' => 5, 'stage' => Stage::Done]);
    repair(['title' => 'Far', 'minutes' => 50]);
    $near = 'filter[near][km]=5&filter[near][place][lat]=2.5&filter[near][place][lng]=1';

    expect(titlesOf($near))->toBe(['Close'])
        ->and(titlesOf($near.'&filter[near][stage]=waiting'))->toBe([])
        ->and(bench($near)['filterIndicators'])->toEqual(['near' => [['label' => 'Within 5 km', 'removable' => true]]])
        ->and(titlesOf($near.'&filter[near][stage]=lost'))->toHaveCount(2)
        ->and(titlesOf('filter[near][km]=5&filter[near][place][lat]=NaN&filter[near][place][lng]=1'))->toHaveCount(2)
        ->and(titlesOf('filter[near][km]=5&filter[near][place][lat]=2'))->toHaveCount(2)
        ->and(titlesOf('filter[near][place][lat]=2&filter[near][place][lng]=1'))->toHaveCount(2)
        ->and(data_get(bench(), 'resource.table.filters.0'))->toEqual(['component' => 'VenueRadius', 'custom' => 'filter', 'label' => 'Near', 'name' => 'near', 'props' => ['zoom' => 11]]);
});

it('reads a nested input in a form filter, and drops a value that is no number', function () {
    filtered(fn (): array => [FormFilter::make('near', Near::class, fn (Columns $near): array => [TextInput::make($near->km)->required(), CustomField::make($near->place, 'MapPicker')->required()])
        ->queryUsing(fn (Builder $query, Near $near) => $query->where('minutes', '<=', (int) ($near->km * $near->place->lat)))]);
    repair(['title' => 'Close', 'minutes' => 5]);
    repair(['title' => 'Far', 'minutes' => 50]);

    expect(titlesOf('filter[near][km]=5&filter[near][place][lat]=2.5&filter[near][place][lng]=1'))->toBe(['Close'])
        ->and(titlesOf('filter[near][km]=5'))->toHaveCount(2)
        ->and(titlesOf('filter[near][km]=NaN&filter[near][place][lat]=2.5&filter[near][place][lng]=1'))->toHaveCount(2);
});

it('opens a list on a range that moves with today, in the user\'s time zone', function () {
    filtered(fn (Columns $repair): array => [DateFilter::make($repair->due_at)->default(DateRange::Last7Days)]);
    repair(['title' => 'Seventh', 'due_at' => '2026-12-25 17:00:00']);
    repair(['title' => 'Eighth', 'due_at' => '2026-12-25 16:59:59']);
    repair(['title' => 'Tomorrow', 'due_at' => '2027-01-01 17:00:00']);
    travelTo('2026-12-31 17:00:00');

    expect(titlesOf(''))->toBe(['Seventh'])
        ->and(data_get(bench(), 'query.filters'))->toBe(['due_at' => 'last_7_days'])
        ->and(titlesOf('filter[due_at]=after_today'))->toBe(['Tomorrow'])
        ->and(titlesOf('filter[]='))->toHaveCount(3);
});

it('filters by the date of a related record, over the period that the user chose', function () {
    $ends = [];
    filtered(function () use (&$ends): array {
        return [DateFilter::query('hired')->time()->queryUsing(function (Builder $query, ChosenPeriod $period) use (&$ends): void {
            $ends[] = [$period->first()?->format('c'), $period->last()?->format('Y-m-d\TH:i:s.uP')];
            $query->whereHas('mechanic', fn (Builder $mechanics) => $period->filter($mechanics, 'created_at'));
        })];
    });
    foreach (['Ada' => '2026-12-25 17:00:00', 'Grace' => '2026-12-25 16:59:59'] as $name => $hired) {
        $mechanic = mechanic($name);
        $mechanic->forceFill(['created_at' => $hired])->save();
        repair(['title' => "{$name}'s", 'mechanic_id' => $mechanic->id]);
    }
    repair(['title' => 'Nobody\'s']);
    travelTo('2026-12-31 17:00:00');

    expect(titlesOf('filter[hired]=last_7_days'))->toBe(["Ada's"])
        ->and($ends[0])->toBe(['2026-12-26T00:00:00+07:00', '2027-01-01T23:59:59.999999+07:00'])
        ->and(titlesOf('filter[hired]=..2026-12-25'))->toBe(["Grace's"])
        ->and(end($ends))->toBe([null, '2026-12-25T23:59:59.999999+07:00'])
        ->and(titlesOf('filter[hired]=2026-12-26T00:00..2026-12-26T00:00'))->toBe(["Ada's"])
        ->and(data_get(bench(), 'resource.table.filters.0'))->toEqual(['component' => 'DateFilter', 'label' => 'Hired', 'name' => 'hired', 'time' => true]);
    $asked = count($ends);
    expect(titlesOf('filter[hired]=..'))->toHaveCount(3)->and(titlesOf('filter[hired]=soon'))->toHaveCount(3)->and($ends)->toHaveCount($asked);
});

it('starts a week on the day of the page\'s formatting locale', function () {
    filtered(fn (Columns $repair): array => [DateFilter::make($repair->due_at)]);
    foreach (['Saturday' => '2026-12-26', 'Sunday' => '2026-12-27', 'Monday' => '2026-12-28'] as $title => $day) {
        repair(['title' => $title, 'due_at' => "{$day} 12:00:00"]);
    }
    travelTo('2026-12-30 12:00:00');

    expect(titlesOf('filter[due_at]=this_week'))->toBe(['Sunday', 'Monday'])
        ->and(titlesOf('filter[due_at]=last_week'))->toBe(['Saturday']);
    app()->setLocale('vi');
    expect(titlesOf('filter[due_at]=this_week'))->toBe(['Monday'])
        ->and(titlesOf('filter[due_at]=last_week'))->toBe(['Saturday', 'Sunday']);
});

describe('the query builder', function () {
    beforeEach(function () {
        filtered(fn (Columns $repair): array => [QueryBuilder::make()->constraints([
            TextConstraint::make($repair->title), TextConstraint::make($repair->notes)->nullable(), NumberConstraint::make($repair->minutes)->nullable(), NumberConstraint::make($repair->fee),
            DateConstraint::make($repair->due_at)->nullable(), BooleanConstraint::make($repair->paid), SelectConstraint::enum($repair->stage)->nullable(),
            RelationshipConstraint::make($repair->mechanic), TextConstraint::make($repair->code),
        ])]);
        repair(['title' => 'Kettle', 'notes' => '100% cold', 'minutes' => 10, 'fee' => 19.99, 'due_at' => '2026-12-31 17:30:00', 'paid' => true, 'stage' => Stage::Done, 'mechanic_id' => mechanic('Ada')->id, 'code' => 'K-9']);
        repair(['title' => 'Toaster', 'minutes' => 12, 'fee' => 20, 'due_at' => '2026-12-31 16:30:00', 'stage' => Stage::Waiting]);
        repair(['title' => 'Radio']);
    });

    it('keeps the records that every rule does', function (array $rules, array $titles) {
        expect(titlesOf(ruled($rules)))->toBe($titles);
    })->with([
        'a text' => [[oneRule('title', 'contains', 'O')], ['Toaster', 'Radio']],
        'the start of a text' => [[oneRule('title', 'starts_with', 'to')], ['Toaster']],
        'the end of a text' => [[oneRule('title', 'ends_with', 'O')], ['Radio']],
        'a whole text' => [[oneRule('title', 'equals', 'radio')], ['Radio']],
        'a wildcard as itself' => [[oneRule('notes', 'contains', '0%')], ['Kettle']],
        'a text without a part, or none' => [[oneRule('notes', 'contains.inverse', 'cold')], ['Toaster', 'Radio']],
        'another start, or none' => [[oneRule('notes', 'starts_with.inverse', '100')], ['Toaster', 'Radio']],
        'another end, or none' => [[oneRule('notes', 'ends_with.inverse', 'cold')], ['Toaster', 'Radio']],
        'another text, or none' => [[oneRule('notes', 'equals.inverse', '100% cold')], ['Toaster', 'Radio']],
        'a bound with a fraction' => [[oneRule('minutes', 'is_min', '10.5')], ['Toaster']],
        'an upper bound with a fraction' => [[oneRule('minutes', 'is_max', '10.5')], ['Kettle']],
        'a fraction that no integer equals' => [[oneRule('minutes', 'equals', '10.5')], []],
        'its inverse' => [[oneRule('minutes', 'equals.inverse', '10.5')], ['Kettle', 'Toaster', 'Radio']],
        'another number, or none' => [[oneRule('minutes', 'equals.inverse', '10')], ['Toaster', 'Radio']],
        'the inverse of a bound, without the records of no number' => [[oneRule('minutes', 'is_min.inverse', '11')], ['Kettle']],
        'a bound past the integers' => [[oneRule('minutes', 'is_max', '99999999999999999999')], ['Kettle', 'Toaster']],
        'a bound past the type of the column' => [[oneRule('minutes', 'is_min', '3000000000')], []],
        'a negative bound' => [[oneRule('minutes', 'is_min', '-1.5')], ['Kettle', 'Toaster']],
        'a decimal' => [[oneRule('fee', 'equals', '19.99')], ['Kettle']],
        'a number in another notation' => [[oneRule('fee', 'is_min', '2e1')], ['Toaster']],
        "a day in the user's time zone" => [[oneRule('due_at', 'is_date', '2027-01-01')], ['Kettle']],
        'after a day' => [[oneRule('due_at', 'is_after', '2026-12-31')], ['Kettle']],
        'before a day' => [[oneRule('due_at', 'is_before', '2027-01-01')], ['Toaster']],
        'a month' => [[oneRule('due_at', 'is_month', '2026-12')], ['Toaster']],
        'a year' => [[oneRule('due_at', 'is_year.inverse', '2026')], ['Kettle']],
        'no value' => [[oneRule('due_at', 'is_filled.inverse')], ['Radio']],
        'a boolean' => [[oneRule('paid', 'is_true.inverse')], ['Toaster', 'Radio']],
        'options' => [[oneRule('stage', 'is', ['done', 'waiting'])], ['Kettle', 'Toaster']],
        'another option, or none' => [[oneRule('stage', 'is.inverse', ['done'])], ['Toaster', 'Radio']],
        'such a rule beside another' => [[oneRule('stage', 'is.inverse', ['done']), oneRule('title', 'contains', 'toast')], ['Toaster']],
        'a related record' => [[oneRule('mechanic', 'is_filled')], ['Kettle']],
        'none' => [[oneRule('mechanic', 'is_filled.inverse')], ['Toaster', 'Radio']],
        'a block of groups' => [[oneRule('title', 'contains', 'e'), ['or' => [[oneRule('paid', 'is_true'), oneRule('minutes', 'is_min', '11')], [oneRule('stage', 'is', 'waiting')]]]], ['Toaster']],
    ]);

    it('filters nothing by a tree with a rule that it does not take', function (array $rules) {
        expect(titlesOf(ruled($rules)))->toHaveCount(3)->and(data_get(bench(ruled($rules)), 'query.filters'))->toBe([]);
    })->with([
        'an unknown column' => [[oneRule('title', 'equals', 'Radio'), oneRule('mechanic_id', 'equals', '1')]],
        'a column that the user may not see' => [[oneRule('title', 'equals', 'Radio'), oneRule('code', 'equals', 'K-9')]],
        'an operator of another kind' => [[oneRule('title', 'is_min', '1')]],
        'an unknown operator' => [[oneRule('title', 'is_like', '1')]],
        'no value' => [[oneRule('title', 'contains')]],
        'no number' => [[oneRule('minutes', 'is_min', 'ten')]],
        'no day' => [[oneRule('due_at', 'is_date', '2026-02-30')]],
        'no range of days' => [[oneRule('due_at', 'is_range', 'last_9_days')]],
        'no option' => [[oneRule('stage', 'is', ['done', 'lost'])]],
        'several texts' => [[oneRule('title', 'contains', ['a', 'b'])]],
        'a long text' => [[oneRule('title', 'contains', str_repeat('a', 1001))]],
        'a part of its own' => [[[...oneRule('title', 'equals', 'Radio'), 'x' => '1']]],
        'a rule beside its group' => [[[...oneRule('title', 'equals', 'Radio'), 'or' => [[oneRule('title', 'equals', 'Radio')]]]]],
        'a name in place of a position' => [['a' => oneRule('title', 'equals', 'Radio')]],
        'too many rules' => [array_fill(0, 101, oneRule('title', 'equals', 'Radio'))],
        'too deep a tree' => [array_reduce(range(1, 5), fn (array $rules): array => [['or' => [$rules]]], [oneRule('title', 'equals', 'Radio')])],
    ]);

    it('works out the days of a named range in the user\'s time zone', function (string $now, string $operator, string $range, array $titles) {
        travelTo($now);
        expect(titlesOf(ruled([oneRule('due_at', $operator, $range)])))->toBe($titles);
    })->with([
        'the last minute of its day' => ['2026-12-31 16:59:00', 'is_range', 'today', ['Toaster']],
        'the first of the next' => ['2026-12-31 17:00:00', 'is_range', 'today', ['Kettle']],
        'a range before it' => ['2026-12-31 17:00:00', 'is_range', 'last_month', ['Toaster']],
        'an open end' => ['2026-12-31 17:00:00', 'is_range', 'before_today', ['Toaster']],
        'its inverse, without the records of no date' => ['2026-12-31 17:00:00', 'is_range.inverse', 'this_year', ['Toaster']],
    ]);

    it('takes as many rules and levels as it offers', function () {
        expect(titlesOf(ruled(array_fill(0, 100, oneRule('title', 'equals', 'Radio')))))->toBe(['Radio'])
            ->and(titlesOf(ruled(array_reduce(range(1, 4), fn (array $rules): array => [['or' => [$rules]]], [oneRule('title', 'equals', 'Radio')]))))->toBe(['Radio']);
    });

    it('offers a constraint only to those who see its column', function () {
        expect((array) data_get(bench(), 'resource.table.filters.0.constraints.*.name'))->not->toContain('code');
        switchTo(user('admin', 'admin@example.com'));
        expect(titlesOf(ruled([oneRule('code', 'equals', 'K-9')])))->toBe(['Kettle']);
    });

    it('says that a list reads less than a refused tree asks', function (array $rules, bool $isWhole) {
        $request = Request::create('/?'.ruled($rules));
        expect(ListQuery::readsWhole($request, app(ListTables::class)->of(new RepairResource)))->toBe($isWhole);
    })->with([
        [[oneRule('title', 'equals', 'Radio')], true],
        [[oneRule('title', 'equals', 'Radio'), oneRule('code', 'equals', 'K-9')], false],
    ]);
});

it('orders by a sort of the host', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title)])
        ->defaultSortBy([Sort::using('longest', fn (Builder $query, SortDirection $direction) => $query->orderByRaw('minutes * 2 '.($direction === SortDirection::Descending ? 'desc' : 'asc')), SortDirection::Descending)]));
    repair(['title' => 'Short', 'minutes' => 1]);
    repair(['title' => 'Long', 'minutes' => 9]);

    expect(titlesOf(''))->toBe(['Long', 'Short'])->and(titlesOf('sort=longest'))->toBe(['Short', 'Long'])
        ->and(data_get(bench(), 'query.sort'))->toEqual([['name' => 'longest', 'descending' => true]]);
});
