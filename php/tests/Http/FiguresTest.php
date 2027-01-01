<?php

declare(strict_types=1);

use Carbon\CarbonImmutable;
use Carbon\WeekDay;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Panel;
use Halogen\PanelDefinition;
use Halogen\Schema\Interval;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Models\Booking;
use Halogen\Tests\Fixtures\Models\Member;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\Status;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\PanelTestCase;
use Halogen\Widgets\Partition;
use Halogen\Widgets\PartitionValue;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatRange;
use Halogen\Widgets\Trend;
use Halogen\Widgets\TrendValue;
use Illuminate\Support\Facades\Date;

uses(PanelTestCase::class);

beforeEach(fn () => Date::setTestNow('2026-12-09 15:30:00'));

/**
 * A stat's value, how it compares, and its range.
 *
 * @param  Stat<*>  $stat
 * @return array{mixed, mixed, mixed}
 */
function statOf(Stat $stat, ?string $range = null): array
{
    $wire = json_decode((string) json_encode($stat->toSchema($range)), true);
    assert(is_array($wire));

    return [$wire['value'], data_get($wire, 'comparison.change'), $wire['range'] ?? null];
}

/**
 * @param  list<TrendValue>  $trend
 * @return array<string, int|float>
 */
function line(array $trend): array
{
    return array_combine(array_map(fn (TrendValue $value): string => $value->label(), $trend), array_map(fn (TrendValue $value): int|float => $value->value, $trend));
}

/**
 * @param  list<PartitionValue>  $partition
 * @return array<string, int|float>
 */
function groups(array $partition): array
{
    return array_combine(array_map(fn (PartitionValue $value): string => $value->label, $partition), array_map(fn (PartitionValue $value): int|float => $value->value, $partition));
}

function readFrom(string $timezone): void
{
    app()->instance(PanelDefinition::class, Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->timezone($timezone)->definition());
}

it('computes the same figures on every engine', function () {
    $post = new Columns(Post::class);
    $booking = new Columns(Booking::class);
    expect(statOf(Stat::count('Posts', Post::query()))[0])->toBe(0)
        ->and(statOf(Stat::sum('Fees', Post::query(), $post->fee))[0])->toBe('0.00')
        ->and(statOf(Stat::avg('Fee', Post::query(), $post->fee))[0])->toBeNull()
        ->and(statOf(Stat::max('Fee', Post::query(), $post->fee))[0])->toBeNull();

    foreach (['10.10', '20.25', '0.05', null] as $fee) {
        article(['fee' => $fee]);
    }
    foreach ([3, 4, null] as $price) {
        Booking::query()->forceCreate(['title' => 'Talk', 'price' => $price, 'tags' => '[]']);
    }

    expect(statOf(Stat::count('Posts', Post::query()))[0])->toBe(4)
        ->and(statOf(Stat::sum('Fees', Post::query(), $post->fee))[0])->toBe('30.40')
        // 30.40 / 3, a tie away from zero.
        ->and(statOf(Stat::avg('Fee', Post::query(), $post->fee))[0])->toBe('10.13')
        ->and(statOf(Stat::min('Fee', Post::query(), $post->fee))[0])->toBe('0.05')
        ->and(statOf(Stat::max('Fee', Post::query(), $post->fee))[0])->toBe('20.25')
        ->and(statOf(Stat::sum('Prices', Booking::query(), $booking->price))[0])->toBe(7)
        ->and(statOf(Stat::avg('Price', Booking::query(), $booking->price))[0])->toBe(3.5)
        // An order by what the figure doesn't read, and a limit that it keeps.
        ->and(statOf(Stat::sum('Prices', Booking::query()->orderByDesc('title'), $booking->price))[0])->toBe(7)
        ->and(statOf(Stat::sum('Prices', Booking::query()->orderByRaw('price is null')->orderByDesc('price')->limit(1), $booking->price))[0])->toBe(4);
});

it('compares a period with the one before', function () {
    $post = new Columns(Post::class);
    foreach (['-1 days', '-6 days', '-29 days', '-31 days', '-59 days', '-61 days'] as $at) {
        article(['published_at' => Date::now()->modify($at)]);
    }
    article(['published_at' => Date::now()]);
    $stat = fn (): Stat => Stat::count('Published', Post::query())->comparePrevious($post->published_at, 30);

    expect(statOf($stat()))->toBe([3, 0.5, null])
        ->and(statOf($stat()->ranges(StatRange::days(7), StatRange::days(30), StatRange::monthToDate()), '7d'))->toBe([2, null, '7d'])
        ->and(statOf($stat()->ranges(StatRange::days(7), StatRange::days(30), StatRange::monthToDate()), 'mtd'))->toBe([2, 1, 'mtd'])
        ->and(statOf($stat()->ranges(StatRange::days(7), StatRange::days(30)), '3650d'))->toBe([3, 0.5, '30d'])
        ->and(statOf($stat(), '7d'))->toBe([3, 0.5, null]);
});

it('compares the days that it is given with as many before them', function () {
    $post = new Columns(Post::class);
    $member = new Columns(Member::class);
    foreach (['2026-12-09 15:00:00', '2026-12-03 00:00:00', '2026-12-02 15:00:00', '2026-12-02 16:00:00', '2026-11-26 00:00:00', '2026-11-25 23:59:59'] as $at) {
        article(['published_at' => $at]);
    }
    foreach (['2026-12-09', '2026-12-03', '2026-12-02'] as $at => $day) {
        Member::query()->forceCreate(['handle' => "m{$at}", 'password' => 'x', 'born_on' => $day]);
    }
    $published = fn (string $from, string $to): Stat => Stat::count('Published', Post::query())->compareBetween($post->published_at, Date::parse($from), Date::parse($to));

    expect(statOf($published('2026-12-03', '2026-12-09')))->toBe([2, 0, null])
        ->and(statOf($published('2026-12-09', '2026-12-03')))->toBe([2, 0, null])
        ->and(statOf($published('2026-12-02', '2026-12-02')))->toBe([2, null, null])
        ->and(statOf(Stat::count('Born', Member::query())->compareBetween($member->born_on, Date::parse('2026-12-03'), Date::parse('2026-12-09'))))->toBe([2, 1, null])
        ->and(fn () => statOf($published('2026-12-03', '2026-12-09')->ranges(StatRange::days(7)), '7d'))->toThrow(LogicException::class, 'no range replaces');
});

it('keeps a period in its conditions, whatever the query has', function () {
    $post = new Columns(Post::class);
    article(['published_at' => Date::now()->subYear(), 'title' => 'Old']);
    article(['published_at' => Date::now()->subDay(), 'title' => 'New']);

    expect(statOf(Stat::count('Published', Post::query()->where('title', 'Old')->orWhere('title', 'New'))->comparePrevious($post->published_at, 30))[0])->toBe(1);
});

it('starts a month, a quarter and a year at midnight in the page\'s time zone', function () {
    $post = new Columns(Post::class);
    Date::setTestNow('2026-12-31 17:30:00');
    foreach (['2026-12-31 17:00:00', '2026-12-31 16:59:59', '2026-11-30 17:00:00'] as $at) {
        article(['published_at' => $at]);
    }
    $stat = fn (StatRange $range): array => statOf(Stat::count('Published', Post::query())->comparePrevious($post->published_at, 7)->ranges(StatRange::days(7), $range), $range->value);
    $ranges = [StatRange::monthToDate(), StatRange::quarterToDate(), StatRange::yearToDate()];

    expect(array_map(fn (StatRange $range): mixed => $stat($range)[0], $ranges))->toBe([2, 3, 3]);
    readFrom('Asia/Ho_Chi_Minh');
    expect(array_map(fn (StatRange $range): mixed => $stat($range)[0], $ranges))->toBe([1, 1, 1]);
});

it('covers whole days of a date', function () {
    $member = new Columns(Member::class);
    foreach (['2026-12-09', '2026-12-03', '2026-12-02', '2026-12-01', '2026-11-30'] as $at => $day) {
        Member::query()->forceCreate(['handle' => "m{$at}", 'password' => 'x', 'born_on' => $day]);
    }

    expect(statOf(Stat::count('Born', Member::query())->comparePrevious($member->born_on, 7)->ranges(StatRange::days(7), StatRange::monthToDate()), 'mtd'))->toBe([4, null, 'mtd'])
        ->and(statOf(Stat::count('Born', Member::query())->comparePrevious($member->born_on, 7)))->toBe([2, -0.3333333333333333, null])
        ->and(line(Trend::of(Member::query(), $member->born_on)->last(3)->count()))->toBe(['2026-12-07' => 0, '2026-12-08' => 0, '2026-12-09' => 1]);
});

it('refuses a figure of what is no number, and a period of what is no date', function () {
    $post = new Columns(Post::class);
    /** @var Column<Post, int> $flag */
    $flag = new Column(Post::class, 'featured');
    /** @var Column<Post, DateTimeInterface> $title */
    $title = new Column(Post::class, 'title');

    expect(fn () => Stat::sum('Flags', Post::query(), $flag))->toThrow(InvalidArgumentException::class, 'is a boolean')
        ->and(fn () => statOf(Stat::count('Posts', Post::query())->comparePrevious($title, 30)))->toThrow(InvalidArgumentException::class, 'needs a cast to a date')
        ->and(fn () => statOf(Stat::count('Posts', Post::query())->ranges(StatRange::days(7))))->toThrow(LogicException::class, 'comparePrevious()')
        ->and(fn () => statOf(Stat::count('Posts', Post::query())->comparePrevious($post->published_at, 30)->ranges(StatRange::days(7))))->toThrow(LogicException::class, 'lack')
        ->and(fn () => Stat::make('Fee', 1)->money('dong'))->toThrow(InvalidArgumentException::class, 'ISO 4217')
        ->and(fn () => Stat::make('Fee', 1)->url('javascript:alert(1)'))->toThrow(InvalidArgumentException::class);
});

it('buckets a trend by each interval', function (Interval $interval, array $expected) {
    $post = new Columns(Post::class);
    foreach (['2026-12-09 15:30:10' => 1, '2026-12-09 15:29:59' => 2, '2026-12-09 14:00:00' => 4, '2026-12-08 23:59:59' => 8, '2026-12-06 12:00:00' => 16, '2026-11-30 00:00:00' => 32, '2025-12-31 00:00:00' => 64] as $at => $fee) {
        article(['published_at' => $at, 'fee' => $fee]);
    }

    expect(line(Trend::of(Post::query(), $post->published_at)->per($interval)->last(3)->sum($post->fee)))->toEqual($expected);
})->with([
    'minute' => [Interval::Minute, ['2026-12-09T15:28:00Z' => 0, '2026-12-09T15:29:00Z' => 2, '2026-12-09T15:30:00Z' => 1]],
    'hour' => [Interval::Hour, ['2026-12-09T13:00:00Z' => 0, '2026-12-09T14:00:00Z' => 4, '2026-12-09T15:00:00Z' => 3]],
    'day' => [Interval::Day, ['2026-12-07' => 0, '2026-12-08' => 8, '2026-12-09' => 7]],
    'week' => [Interval::Week, ['2026-11-23' => 0, '2026-11-30' => 48, '2026-12-07' => 15]],
    'month' => [Interval::Month, ['2026-10-01' => 0, '2026-11-01' => 32, '2026-12-01' => 31]],
    'year' => [Interval::Year, ['2024-01-01' => 0, '2025-01-01' => 64, '2026-01-01' => 63]],
]);

it('averages a week over its rows, and takes the least of those with a value', function () {
    $post = new Columns(Post::class);
    foreach ([['2026-12-07', '1.00'], ['2026-12-08', '4.00'], ['2026-12-08', '4.00'], ['2026-12-09', null]] as [$at, $fee]) {
        article(['published_at' => "{$at} 10:00", 'fee' => $fee]);
    }
    $trend = fn (): Trend => Trend::of(Post::query(), $post->published_at)->per(Interval::Week)->last(1);

    expect(line($trend()->avg($post->fee)))->toBe(['2026-12-07' => 3.0])
        ->and(line($trend()->min($post->fee)))->toBe(['2026-12-07' => 1.0])
        ->and(line($trend()->max($post->fee)))->toBe(['2026-12-07' => 4.0])
        ->and(line($trend()->count()))->toBe(['2026-12-07' => 4])
        ->and(line($trend()->firstDayOfWeek(WeekDay::Wednesday)->count()))->toBe(['2026-12-09' => 1]);
});

it('covers the days that it is given', function () {
    $post = new Columns(Post::class);
    foreach (['2026-11-30 23:59:59', '2026-12-01 00:00:00', '2026-12-02 23:59:59', '2026-12-03 00:00:00'] as $at) {
        article(['published_at' => $at]);
    }
    $trend = Trend::of(Post::query(), $post->published_at)->between(CarbonImmutable::parse('2026-12-02'), CarbonImmutable::parse('2026-12-01'));

    expect(line($trend->count()))->toBe(['2026-12-01' => 1, '2026-12-02' => 1])
        ->and(array_map(fn (TrendValue $value): bool => $value->isPartial, $trend->count()))->toBe([false, false])
        ->and(fn () => $trend->between(CarbonImmutable::parse('0001-01-01'), CarbonImmutable::parse('9999-12-31'))->count())->toThrow(LogicException::class, 'longer interval');
});

it('buckets a trend in the page\'s time zone, wherever the application stores its dates', function (array $case) {
    /** @var array{now: string, timezone: string, interval: string, weekStart?: string, last?: int, between?: array{string, string}, records: list<string>, buckets: list<array{label: string, start: string, count: int, filter: string, partial?: bool}>} $case */
    $post = new Columns(Post::class);
    Date::setTestNow(CarbonImmutable::parse($case['now']));
    readFrom($case['timezone']);
    $wanted = array_map(fn (array $bucket): array => [$bucket['label'], $bucket['start'], $bucket['count'], $bucket['filter'], $bucket['partial'] ?? false], $case['buckets']);

    foreach (['UTC', 'Asia/Tokyo'] as $stored) {
        config(['app.timezone' => $stored]);
        date_default_timezone_set($stored);
        Post::query()->forceDelete();
        foreach ($case['records'] as $at) {
            article(['published_at' => CarbonImmutable::parse($at)->setTimezone($stored)]);
        }
        $trend = Trend::of(Post::query(), $post->published_at)->per(Interval::from($case['interval']))->last($case['last'] ?? 1);
        if (isset($case['between'])) {
            $trend->between(new DateTimeImmutable($case['between'][0]), new DateTimeImmutable($case['between'][1]));
        }
        if (($case['weekStart'] ?? null) === 'sunday') {
            $trend->firstDayOfWeek(WeekDay::Sunday);
        }

        $filters = [];
        $trend->urlUsing(function (string $days) use (&$filters): null {
            $filters[] = $days;

            return null;
        });
        $values = $trend->count();

        expect(array_map(fn (TrendValue $value, string $filter): array => [$value->label(), $value->start->utc()->toIso8601ZuluString(), $value->value, $filter, $value->isPartial], $values, $filters))->toBe($wanted);
    }
    date_default_timezone_set('UTC');
})->with(function (): array {
    /** @var array{cases: list<array<string, mixed>>} $vectors */
    $vectors = json_decode((string) file_get_contents(Contract::root().'/conformance/vectors/trend-buckets.json'), true, flags: JSON_THROW_ON_ERROR);

    return array_map(fn (array $case): array => [$case], array_column($vectors['cases'], null, 'why'));
});

it('counts this month as the chart beside it does', function (string $timezone) {
    $post = new Columns(Post::class);
    Date::setTestNow('2026-12-01 03:30:00');
    readFrom($timezone);
    foreach (['2026-11-01 03:59:59', '2026-11-01 04:00:00', '2026-11-30 16:59:59', '2026-11-30 17:00:00', '2026-12-01 03:29:59'] as $at) {
        article(['published_at' => $at]);
    }
    $stat = Stat::count('Published', Post::query())->comparePrevious($post->published_at, 7)->ranges(StatRange::days(7), StatRange::monthToDate());
    $month = array_last(Trend::of(Post::query(), $post->published_at)->per(Interval::Month)->last(1)->count());

    expect(statOf($stat, 'mtd')[0])->toBe($month->value);
})->with(['Asia/Ho_Chi_Minh', 'America/New_York', 'UTC']);

it('stores and buckets in the time zone of the application, over a change of its clock', function () {
    config(['app.timezone' => 'America/New_York']);
    date_default_timezone_set('America/New_York');
    // At 2:00 the clock went back to 1:00.
    Date::setTestNow(CarbonImmutable::parse('2026-11-01T08:30:00Z'));
    $post = new Columns(Post::class);
    foreach (['2026-11-01T03:59:00Z', '2026-11-01T04:30:00Z', '2026-11-01T05:30:00Z', '2026-11-01T06:30:00Z', '2026-11-01T08:10:00Z'] as $at) {
        article(['published_at' => CarbonImmutable::parse($at)->setTimezone('America/New_York')]);
    }
    $trend = fn (Interval $interval): Trend => Trend::of(Post::query(), $post->published_at)->per($interval);

    expect(line($trend(Interval::Day)->last(2)->count()))->toBe(['2026-10-31' => 1, '2026-11-01' => 4])
        ->and(array_sum(line($trend(Interval::Hour)->last(6)->count())))->toBe(5)
        ->and(line($trend(Interval::Hour)->last(6)->count()))->toMatchArray(['2026-11-01T04:00:00Z' => 1, '2026-11-01T05:00:00Z' => 2, '2026-11-01T08:00:00Z' => 1]);
    date_default_timezone_set('UTC');
});

it('groups by a related record, and by the values of a column', function () {
    $post = new Columns(Post::class);
    [$ada, $bob] = [user('writer', 'ada@example.com', 'Ada'), user('writer', 'bob@example.com', 'Bob')];
    article(['author_id' => $bob->id, 'fee' => '2.50', 'status' => Status::Published, 'featured' => true]);
    article(['author_id' => $ada->id, 'fee' => '1.50', 'status' => Status::Published]);
    article(['author_id' => $bob->id, 'fee' => '4.00', 'status' => Status::Draft]);

    expect(groups(Partition::by(Post::query(), $post->author->name)->count()))->toBe(['Ada' => 1, 'Bob' => 2])
        ->and(groups(Partition::by(Post::query(), $post->author->name)->sum($post->fee)))->toBe(['Ada' => 1.5, 'Bob' => 6.5])
        ->and(groups(Partition::by(Post::query(), $post->status)->count()))->toBe(['Draft' => 1, 'In review' => 0, 'Published' => 2])
        ->and(groups(Partition::by(Post::query(), $post->featured)->count()))->toBe(['Yes' => 1, 'No' => 2])
        ->and(groups(Partition::by(Post::query(), $post->status)->options(['published' => 'Out'])->count()))->toBe(['Out' => 2, 'Other' => 1])
        ->and(fn () => Partition::by(User::query(), (new Columns(User::class))->role)->count())->toThrow(InvalidArgumentException::class, 'options()');
});
