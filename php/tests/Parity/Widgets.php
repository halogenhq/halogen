<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Carbon\CarbonImmutable;
use Halogen\Schema\Color;
use Halogen\Schema\Curve;
use Halogen\Schema\Icon;
use Halogen\Schema\Interval;
use Halogen\Widgets\Chart;
use Halogen\Widgets\Dataset;
use Halogen\Widgets\EmptyState;
use Halogen\Widgets\Formatted;
use Halogen\Widgets\PartitionValue;
use Halogen\Widgets\Stat;
use Halogen\Widgets\TrendValue;
use Halogen\Widgets\Widget;

/** The widgets that the corpus holds, by file and case. */
final class Widgets
{
    /** @return array<string, list<list<Widget>>> */
    public static function files(): array
    {
        return ['chart-widgets' => self::charts(), 'stat-progress' => self::progress(), 'stat-values' => self::values()];
    }

    /** @return list<list<Widget>> */
    private static function charts(): array
    {
        $weeks = fn (int $last, int $current): array => [
            new TrendValue(CarbonImmutable::parse('2026-11-23'), Interval::Week, $last),
            new TrendValue(CarbonImmutable::parse('2026-11-30'), Interval::Week, $current, isPartial: true),
        ];
        $sections = [new PartitionValue('News', 8), new PartitionValue('Tutorials', 3)];

        return [
            [new FixedChart(
                'posts-per-week',
                'Posts per week',
                Chart::bar()->trend('News', $weeks(3, 5))->dataset(Dataset::make('Tutorials', [1, 2])->color(Color::Info))->stacked()->maxHeight(240)->collapsible()->curve(Curve::Smooth),
                ['quarter' => 'Last 12 weeks', 'year' => 'This year'],
            )],
            [
                new FixedChart('posts-by-section', 'Posts by section', Chart::polarArea()->partition('Posts', $sections)),
                new FixedChart('reading', 'Reading by section', Chart::radar()->labels(['News', 'Tutorials', 'Opinion'])->dataset(Dataset::make('Views', [120, 80, 40]))),
                new FixedChart('talks', 'Talks by length and audience', Chart::bubble()->dataset(Dataset::bubbles('Talks', [[20, 40, 3], [45, 90, 5]]))),
            ],
            [new FixedChart(
                'audience-growth',
                'Audience growth',
                Chart::line()->emptyState(EmptyState::make('No subscribers yet')->description('Readers who subscribe show here.')->action('Add a subscriber', '/admin/subscribers/create')),
            )],
            [new FixedStats('posts-overview', 'Posts', [
                Stat::make('Published', 112)->icon(Icon::Newspaper)->url('/admin/posts?tab=published')->description('In the last 30 days')
                    ->color(Color::Success)->descriptionColor(Color::Gray)->chartColor(Color::Info)->chart([3, 5, 4, 8]),
                Stat::make('Pending comments', 4),
            ])],
        ];
    }

    /** @return list<list<Widget>> */
    private static function progress(): array
    {
        return [[new FixedStats('audience-overview', 'Audience', [
            Stat::make('Seats reserved', 52)->target(80)->color(Color::Info),
            Stat::make('Costs', '1800.50')->money('eur')->target('2000')->lowerIsBetter(),
            Stat::make('Refunds', 1999)->minorUnits()->money('USD')->target(2500),
            Stat::make('Delivered', 0)->target(0),
        ])]];
    }

    /** @return list<list<Widget>> */
    private static function values(): array
    {
        return [[new FixedStats('backups-overview', 'Backups', [
            Stat::make('Archives', Formatted::bytes(1_250_000_000))->description('Newest on :newest, after :took')
                ->descriptionValue('newest', Formatted::date(CarbonImmutable::parse('2026-12-17T09:30:00Z')))
                ->descriptionValue('took', Formatted::duration(125)),
            Stat::make('Ends at', Formatted::time(CarbonImmutable::parse('2026-12-17T21:00:00Z'))),
        ])]];
    }
}
